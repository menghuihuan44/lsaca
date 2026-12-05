//! Item collection, hoisting, type name resolution and layout checks.
//!
//! All items are collected before any body is checked (items are hoisted and
//! visible throughout the program). Items nested in blocks are hoisted too.

use std::collections::{HashMap, HashSet};

use super::check::Checker;
use super::generics::{
    DefOrigin, EnumInstance, FnInstance, GEnumDef, GFnDef, GStructDef, GenericOwner, ImplInfo,
    ImplMethod, StructInstance,
};
use super::itype::ITy;
use super::modules::{Binding, BuiltinTypeKind, DefRef, ModuleId};
use super::tree::TBlock;
use crate::ast::{
    self, Block, EnumDecl, Expr, ExprKind, FieldDef, FnDecl, ImplBlock, Item, LetStmt, Program,
    Stmt, StructDecl, TraitRef, TypeAliasDecl, TypeExpr, VariantDef, VecLit, Visibility,
};
use crate::diag::{Diagnostic, Diagnostics};
use crate::span::Span;
use crate::types::{SelfKind, Ty};

/// Largest array length accepted in a type or a repeat literal.
pub const MAX_ARRAY_LEN: usize = 1_048_576;

/// Keep only type parameters. v2.2 erases lifetimes completely, so generic
/// environments, instance names and arity checks count type parameters only.
pub fn only_type_generics(generics: &[crate::ast::GenericParam]) -> Vec<crate::ast::GenericParam> {
    generics
        .iter()
        .filter(|param| !param.kind.is_lifetime())
        .cloned()
        .collect()
}

/// Drop lifetime arguments from an explicit type-argument list. Lifetime
/// arguments are elided (erased) and never take part in arity checks.
pub fn only_type_args(args: &[crate::ast::TypeExpr]) -> Vec<crate::ast::TypeExpr> {
    args.iter()
        .filter(|arg| !matches!(arg, crate::ast::TypeExpr::Lifetime(_)))
        .cloned()
        .collect()
}

/// Names of the lifetime parameters declared by an item or function.
pub fn declared_lifetimes(generics: &[crate::ast::GenericParam]) -> Vec<String> {
    generics
        .iter()
        .filter(|param| param.kind.is_lifetime())
        .map(|param| param.name.clone())
        .collect()
}

/// Whether a type expression mentions an explicitly named lifetime. v2.2
/// erases lifetimes from the type model, so the elision rules (E0106) consult
/// the written form instead: an explicit lifetime names its source and needs no
/// elision.
pub fn has_explicit_lifetime(ty: &TypeExpr) -> bool {
    match ty {
        TypeExpr::Ref {
            lifetime, inner, ..
        } => {
            matches!(lifetime, Some(lifetime) if lifetime.name != "_" && lifetime.name != "static")
                || has_explicit_lifetime(inner)
        }
        TypeExpr::Path { generics, .. } => generics.iter().any(has_explicit_lifetime),
        TypeExpr::Tuple { elems, .. } => elems.iter().any(has_explicit_lifetime),
        TypeExpr::Fn { params, ret, .. } => {
            params.iter().any(has_explicit_lifetime) || has_explicit_lifetime(ret)
        }
        TypeExpr::Array { elem, .. } => has_explicit_lifetime(elem),
        TypeExpr::Ptr { inner, .. } => has_explicit_lifetime(inner),
        TypeExpr::Dyn(trait_ref) => trait_ref.args.iter().any(has_explicit_lifetime),
        TypeExpr::Slice { elem, .. } => has_explicit_lifetime(elem),
        TypeExpr::Lifetime(_) => false,
    }
}

/// True when the type names a declared type parameter and nothing else,
/// for example the `T` in `fn unwrap<T>(self) -> T`.
///
/// Such a return type is not a reference *in the signature*: it only becomes
/// one when the parameter is instantiated with a reference type. Lifetime
/// elision rules do not apply to it, so instantiating `Option<T>::unwrap` with
/// `&mut i64` must not look like a `&mut` return borrowing from an owned
/// `Option` input.
pub fn type_is_bare_generic_param(ty: &TypeExpr, generics: &[ast::GenericParam]) -> bool {
    match ty {
        TypeExpr::Path {
            name,
            generics: args,
            ..
        } => {
            args.is_empty()
                && generics
                    .iter()
                    .any(|param| !param.kind.is_lifetime() && param.name == *name)
        }
        _ => false,
    }
}

/// Whether the written type mentions a reference anywhere. Lifetime elision
/// (E0106/E0596) only applies when the signature literally contains a
/// reference; a container such as `HashMap<K, V>` becomes borrowed only after
/// its parameters are instantiated with reference arguments, and that is a
/// storage problem reported elsewhere.
pub fn type_expr_has_ref(ty: &TypeExpr) -> bool {
    match ty {
        TypeExpr::Ref { .. } => true,
        TypeExpr::Path { generics, .. } => generics.iter().any(type_expr_has_ref),
        TypeExpr::Tuple { elems, .. } => elems.iter().any(type_expr_has_ref),
        TypeExpr::Fn { params, ret, .. } => {
            params.iter().any(type_expr_has_ref) || type_expr_has_ref(ret)
        }
        TypeExpr::Array { elem, .. } => type_expr_has_ref(elem),
        TypeExpr::Ptr { .. } => false,
        TypeExpr::Dyn(trait_ref) => trait_ref.args.iter().any(type_expr_has_ref),
        TypeExpr::Slice { elem, .. } => type_expr_has_ref(elem),
        TypeExpr::Lifetime(_) => false,
    }
}

/// Identifies a struct or enum by its dense index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TypeKey {
    Struct(usize),
    Enum(usize),
}

#[derive(Clone, Debug)]
pub struct StructField {
    pub name: String,
    pub name_span: Span,
    pub ty: ITy,
}

#[derive(Clone, Debug)]
pub struct StructInfo {
    pub name: String,
    /// Module that declares the struct (name resolution and privacy).
    pub module: ModuleId,
    /// Unique C identifier for this type (generic instances get a mangled name).
    pub c_name: String,
    /// Set for monomorphized generic instances.
    pub generic: Option<StructInstance>,
    pub span: Span,
    pub decl_fields: Vec<FieldDef>,
    /// True for tuple structs such as Point(i64, i64).
    pub tuple: bool,
    /// True for unit structs such as struct Unit;.
    pub unit: bool,
    pub fields: Vec<StructField>,
    pub fields_resolved: bool,
    /// True when the declaration carried #[repr(C)].
    pub repr_c: bool,
}

#[derive(Clone, Debug)]
pub struct VariantInfo {
    pub name: String,
    pub span: Span,
    pub fields: Vec<ITy>,
}

#[derive(Clone, Debug)]
pub struct EnumInfo {
    pub name: String,
    /// Module that declares the enum (name resolution and privacy).
    pub module: ModuleId,
    /// Unique C identifier for this type (generic instances get a mangled name).
    pub c_name: String,
    /// Set for monomorphized generic instances.
    pub generic: Option<EnumInstance>,
    pub span: Span,
    pub decl_variants: Vec<VariantDef>,
    pub variants: Vec<VariantInfo>,
    pub variants_resolved: bool,
}

#[derive(Clone, Debug)]
pub struct UnionField {
    pub name: String,
    pub name_span: Span,
    pub ty: ITy,
}

/// A union declaration. Unions never have generics or methods in v2.5.
#[derive(Clone, Debug)]
pub struct UnionInfo {
    pub name: String,
    pub module: ModuleId,
    pub c_name: String,
    pub span: Span,
    pub decl_fields: Vec<FieldDef>,
    pub fields: Vec<UnionField>,
    pub fields_resolved: bool,
}

#[derive(Clone, Debug)]
pub struct AliasInfo {
    pub name: String,
    pub module: ModuleId,
    pub span: Span,
    pub target: TypeExpr,
    pub resolved: Option<ITy>,
    pub resolving: bool,
}

/// A constant value produced by const evaluation.
#[derive(Clone, Debug)]
pub enum ConstVal {
    Int(i128),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),
    Unit,
}

impl ConstVal {
    pub fn to_lit(&self) -> super::tree::TLit {
        use super::tree::TLit;
        match self {
            ConstVal::Int(value) => TLit::Int(*value),
            ConstVal::Float(value) => TLit::Float(*value),
            ConstVal::Bool(value) => TLit::Bool(*value),
            ConstVal::Char(value) => TLit::Char(*value),
            ConstVal::Str(value) => TLit::Str(value.clone()),
            ConstVal::Unit => TLit::Unit,
        }
    }
}

#[derive(Clone, Debug)]
pub enum ConstState {
    Unresolved,
    InProgress,
    Done { ty: Ty, value: ConstVal },
}

#[derive(Clone, Debug)]
pub struct ConstItem {
    pub decl: ast::ConstDecl,
    pub c_name: String,
    /// Module that declares the constant.
    pub module: ModuleId,
    pub state: ConstState,
}

#[derive(Clone, Debug)]
pub struct FnSig {
    pub params: Vec<ITy>,
    pub ret: ITy,
    /// Parameter index the elided return lifetime is borrowed from, if the
    /// return type is a reference (v1.3 elision, design R6).
    pub ret_ref_source: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct FnInfo {
    pub name: String,
    pub display: String,
    pub c_name: String,
    /// Module that declares the function and its visibility.
    pub module: ModuleId,
    pub vis: Visibility,
    pub decl: FnDecl,
    /// Which program declared this function (user code or the std prelude).
    pub origin: DefOrigin,
    /// Set for functions instantiated from a generic definition.
    pub generic: Option<FnInstance>,
    /// User call-site span recorded when this instance was created with
    /// unresolved type arguments.
    ///
    /// The body of such a standard-library instance cannot be checked: it calls
    /// generic functions that need the missing arguments. The inference failure
    /// belongs to the caller, so `check_fn` reports an ordinary E0282 at this
    /// span instead of an internal standard-library error.
    pub deferred_span: Option<Span>,
    /// Instantiated impl self type of a method, if any.
    pub self_ty: Option<ITy>,
    /// Monomorphization depth, used for the E0275 recursion limit.
    pub instantiation_depth: usize,
    pub owner: Option<TypeKey>,
    pub self_kind: Option<SelfKind>,
    /// Set for functions declared in an extern "C" block: the symbol is
    /// called verbatim and the declaration has no body.
    pub extern_abi: Option<crate::hir::ExternAbi>,
    /// True for unsafe fn, every extern "C" function, and the intrinsic
    /// declarations that the standard library marks as unsafe operations.
    pub is_unsafe: bool,
    pub sig: Option<FnSig>,
    pub checked: Option<TBlock>,
    pub param_cnames: Vec<String>,
    pub name_span: Span,
    pub span: Span,
}

impl FnInfo {
    pub fn is_method(&self) -> bool {
        self.owner.is_some() && self.self_kind.is_some()
    }

    pub fn ret(&self) -> ITy {
        match &self.sig {
            Some(sig) => sig.ret.clone(),
            None => ITy::Unit,
        }
    }

    pub fn params(&self) -> Vec<ITy> {
        match &self.sig {
            Some(sig) => sig.params.clone(),
            None => Vec::new(),
        }
    }
}

/// Standard-library intrinsic declarations whose operation is unsafe. Calling
/// one requires an unsafe context, like an extern "C" function.
pub fn intrinsic_is_unsafe(name: &str) -> bool {
    matches!(
        name,
        "__str_from_raw_parts"
            | "__vec_into_raw_parts"
            | "__vec_from_raw_parts"
            | "__maybe_uninit_assume_init"
    )
}

pub fn sanitize_c_ident(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push('_');
    }
    if out
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
    {
        out.insert(0, '_');
    }
    out
}

// ---------------------------------------------------------------------------
// AST walking: gather every item, including ones nested inside blocks.
// ---------------------------------------------------------------------------

fn gather_item<'a>(item: &'a Item, out: &mut Vec<&'a Item>) {
    out.push(item);
    match item {
        Item::Fn(decl) => {
            if let Some(body) = &decl.body {
                scan_block(body, out);
            }
        }
        Item::Impl(block) => {
            for func in &block.fns {
                if let Some(body) = &func.body {
                    scan_block(body, out);
                }
            }
        }
        Item::Const(decl) => scan_expr(&decl.value, out),
        _ => {}
    }
}

fn scan_block<'a>(block: &'a Block, out: &mut Vec<&'a Item>) {
    for stmt in &block.stmts {
        match stmt {
            Stmt::Item(item) => gather_item(item, out),
            Stmt::Let(LetStmt { init, .. }) => {
                if let Some(init) = init {
                    scan_expr(init, out);
                }
            }
            Stmt::Expr(expr) => scan_expr(expr, out),
            Stmt::Empty(_) => {}
        }
    }
    if let Some(tail) = &block.tail {
        scan_expr(tail, out);
    }
}

fn scan_expr<'a>(expr: &'a Expr, out: &mut Vec<&'a Item>) {
    match &expr.kind {
        ExprKind::Lit(_) | ExprKind::Path(_) | ExprKind::Continue { .. } => {}
        ExprKind::Unary { expr, .. }
        | ExprKind::Cast { expr, .. }
        | ExprKind::TupleField { base: expr, .. }
        | ExprKind::Try { expr }
        | ExprKind::Ref { expr, .. }
        | ExprKind::Deref { expr }
        | ExprKind::Field { base: expr, .. } => scan_expr(expr, out),
        ExprKind::Binary { lhs, rhs, .. } => {
            scan_expr(lhs, out);
            scan_expr(rhs, out);
        }
        ExprKind::Assign { target, value, .. } => {
            scan_expr(target, out);
            scan_expr(value, out);
        }
        ExprKind::Call { callee, args } => {
            scan_expr(callee, out);
            for arg in args {
                scan_expr(arg, out);
            }
        }
        ExprKind::MethodCall { receiver, args, .. } => {
            scan_expr(receiver, out);
            for arg in args {
                scan_expr(arg, out);
            }
        }
        ExprKind::Index { base, index } => {
            scan_expr(base, out);
            scan_expr(index, out);
        }
        ExprKind::Slice {
            base, start, end, ..
        } => {
            scan_expr(base, out);
            if let Some(start) = start {
                scan_expr(start, out);
            }
            if let Some(end) = end {
                scan_expr(end, out);
            }
        }
        ExprKind::If(if_expr) => {
            scan_expr(&if_expr.cond, out);
            scan_block(&if_expr.then_block, out);
            if let Some(else_expr) = &if_expr.else_expr {
                scan_expr(else_expr, out);
            }
        }
        ExprKind::Match(match_expr) => {
            scan_expr(&match_expr.scrutinee, out);
            for arm in &match_expr.arms {
                if let Some(guard) = &arm.guard {
                    scan_expr(guard, out);
                }
                scan_expr(&arm.body, out);
            }
        }
        ExprKind::Block(block) => scan_block(block, out),
        ExprKind::Unsafe(block) => scan_block(block, out),
        ExprKind::Loop { body, .. } => scan_block(body, out),
        ExprKind::While { cond, body, .. } => {
            scan_expr(cond, out);
            scan_block(body, out);
        }
        ExprKind::For { iter, body, .. } => {
            scan_expr(iter, out);
            scan_block(body, out);
        }
        ExprKind::Range { start, end, .. } => {
            scan_expr(start, out);
            scan_expr(end, out);
        }
        ExprKind::Closure(closure) => scan_expr(&closure.body, out),
        ExprKind::StructLit { fields, .. } => {
            for field in fields {
                scan_expr(&field.value, out);
            }
        }
        ExprKind::Tuple(exprs) => {
            for expr in exprs {
                scan_expr(expr, out);
            }
        }
        ExprKind::Vec(vec_lit) => match vec_lit {
            VecLit::List(exprs) => {
                for expr in exprs {
                    scan_expr(expr, out);
                }
            }
            VecLit::Repeat { value, count } => {
                scan_expr(value, out);
                scan_expr(count, out);
            }
        },
        ExprKind::Macro(macro_call) => {
            for arg in &macro_call.args {
                scan_expr(arg, out);
            }
        }
        ExprKind::Array { elems } => {
            for elem in elems {
                scan_expr(elem, out);
            }
        }
        ExprKind::ArrayRepeat { value, len } => {
            scan_expr(value, out);
            scan_expr(len, out);
        }
        ExprKind::Break { value, .. } => {
            if let Some(value) = value {
                scan_expr(value, out);
            }
        }
        ExprKind::Return(value) => {
            if let Some(value) = value {
                scan_expr(value, out);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Collection phase
// ---------------------------------------------------------------------------

impl<'a> Checker<'a> {
    /// Build the module tree of one program and record the items of every
    /// module. Call [Checker::register_collected_items] once all crates (user
    /// program, dependencies and the prelude) have been collected.
    ///
    /// Used by the type-checker tests; kept next to the collection API.
    #[allow(dead_code)]
    pub fn collect_items_only(&mut self, program: &Program, origin: DefOrigin) {
        let module = self.current_crate_root();
        self.modules[module].origin = origin;
        self.collect_program_items(module, &program.items);
    }

    /// Collect the module tree rooted at `module`.
    pub fn collect_program_items(&mut self, module: ModuleId, items: &[Item]) {
        self.collect_module_tree(module, items);
    }

    fn collect_module_tree(&mut self, module: ModuleId, items: &[Item]) {
        let mut own: Vec<Item> = Vec::new();
        for item in items {
            match item {
                Item::Mod(decl) => {
                    let child = self.child_module(
                        module,
                        &decl.name,
                        decl.name_span,
                        decl.vis.clone(),
                        decl.span,
                    );
                    self.collect_module_tree(child, &decl.items);
                }
                other => own.push(other.clone()),
            }
        }
        // Items nested inside blocks and const initializers are hoisted into
        // the surrounding module, as in version 1.6.
        let mut nested: Vec<&Item> = Vec::new();
        for item in &own {
            match item {
                Item::Fn(decl) => {
                    if let Some(body) = &decl.body {
                        scan_block(body, &mut nested);
                    }
                }
                Item::Impl(block) => {
                    for func in &block.fns {
                        if let Some(body) = &func.body {
                            scan_block(body, &mut nested);
                        }
                    }
                }
                Item::Const(decl) => scan_expr(&decl.value, &mut nested),
                _ => {}
            }
        }
        let nested_items: Vec<Item> = nested.into_iter().cloned().collect();
        self.module_items[module].extend(own);
        self.module_items[module].extend(nested_items);
    }

    /// Register every collected module scope: type names first, then values,
    /// then `use` declarations, so imports can see the items of their module.
    pub fn register_collected_items(&mut self) {
        let module_count = self.modules.len();
        for module in 0..module_count {
            self.current_module = module;
            self.collecting_origin = self.modules[module].origin;
            self.force_public_items = self.modules[module].origin.is_prelude();
            let items = self.module_items[module].clone();
            for item in &items {
                match item {
                    Item::Struct(decl) => self.register_struct(decl),
                    Item::Enum(decl) => self.register_enum(decl),
                    Item::Union(decl) => self.register_union(decl),
                    Item::TypeAlias(decl) => self.register_alias(decl),
                    Item::Trait(decl) => self.register_trait_decl(decl),
                    _ => {}
                }
            }
            for item in &items {
                match item {
                    Item::Fn(decl) => self.register_free_fn(decl),
                    Item::ExternBlock(block) => {
                        for func in &block.fns {
                            self.register_extern_fn(&block.abi, block.abi_span, func);
                        }
                    }
                    Item::Impl(block) => {
                        self.pending_impls
                            .push((block.clone(), self.collecting_origin, module))
                    }
                    Item::Const(decl) => self.register_const(decl),
                    _ => {}
                }
            }
            for item in &items {
                if let Item::Use(decl) = item {
                    self.collect_use_decl(module, decl);
                }
            }
        }
        self.force_public_items = false;
        self.current_module = self.crate_roots[self.root_crate];
        self.collecting_origin = DefOrigin::User;
    }

    /// Register every deferred impl block. Called after all programs (user and
    /// prelude) have been collected, so impls can name traits declared by any
    /// of them.
    pub fn register_pending_impls(&mut self) {
        let pending = std::mem::take(&mut self.pending_impls);
        for (block, origin, module) in pending {
            self.collecting_origin = origin;
            self.current_module = module;
            self.register_impl(&block);
        }
        self.collecting_origin = DefOrigin::User;
        self.current_module = self.crate_roots[self.root_crate];
    }

    /// Visibility written on an item, forced public inside the standard
    /// library so user code can see prelude items.
    pub(super) fn item_visibility(&self, vis: &Visibility) -> Visibility {
        if self.force_public_items {
            Visibility::Public
        } else {
            vis.clone()
        }
    }

    /// Whether the inherent method or associated function `fn_id` is visible
    /// from the current module.
    ///
    /// The visibility written on the method decides on its own: a `pub` method
    /// of a type declared in a private module is callable wherever the type can
    /// be named, exactly like Rust.
    pub fn method_visible(&self, fn_id: usize) -> bool {
        let info = &self.fns[fn_id];
        self.visibility_allows_decl(&info.vis, info.module, self.privacy_module())
    }

    fn module_prefix(&self, module: ModuleId) -> String {
        self.modules[module].prefix.clone()
    }

    pub(super) fn report_duplicate_type(&mut self, name: &str, span: Span, previous: Span) {
        let mut diag = Diagnostic::error(
            format!("the name '{}' is defined multiple times", name),
            span,
        )
        .with_code("E0428");
        diag = diag.with_label(previous, format!("previous definition of '{}' here", name));
        self.diagnostics.push(diag);
    }

    fn register_struct(&mut self, decl: &StructDecl) {
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_type_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            self.report_duplicate_type(&decl.name, decl.name_span, previous);
            return;
        }
        // The standard library declares the builtin types as marker structs so
        // user code can name them; the declaration creates a builtin type
        // definition instead of a user struct and its fields are ignored.
        if let Some(kind) = BuiltinTypeKind::from_name(&decl.name) {
            if self.collecting_origin.is_prelude() {
                let expected = kind.arity();
                if decl.generics.len() != expected {
                    self.error_code(
                        format!(
                            "builtin type {} takes {} type argument{} but {} were supplied",
                            decl.name,
                            expected,
                            if expected == 1 { "" } else { "s" },
                            decl.generics.len()
                        ),
                        decl.name_span,
                        "E0107",
                    );
                }
                self.insert_type_binding(
                    module,
                    &decl.name,
                    DefRef::BuiltinType(kind),
                    decl.name_span,
                    vis,
                );
                return;
            }
            self.error_code_note(
                format!("the name '{}' is defined multiple times", decl.name),
                decl.name_span,
                "E0428",
                format!(
                    "builtin type '{}' is provided by the standard library and cannot be redefined",
                    decl.name
                ),
            );
            return;
        }
        let field_types: Vec<(TypeExpr, Span)> = decl
            .kind
            .fields()
            .into_iter()
            .map(|field| (field.ty, field.name_span))
            .collect();
        self.check_decl_field_lifetimes(&decl.generics, &field_types);
        let prefix = self.module_prefix(module);
        let base = format!("{}{}", prefix, sanitize_c_ident(&decl.name));
        let type_generics = only_type_generics(&decl.generics);
        if !type_generics.is_empty() {
            self.validate_generic_params(&type_generics);
            let def_id = self.generic_structs.len();
            self.generic_structs.push(GStructDef {
                name: decl.name.clone(),
                generics: type_generics,
                decl: decl.clone(),
                instances: HashMap::new(),
                module,
                c_name_base: base,
            });
            self.insert_type_binding(
                module,
                &decl.name,
                DefRef::GenericStruct(def_id),
                decl.name_span,
                vis,
            );
            return;
        }
        let id = self.structs.len();
        let c_name = self.alloc_c_name(base);
        self.structs.push(StructInfo {
            name: decl.name.clone(),
            module,
            c_name,
            generic: None,
            span: decl.span,
            decl_fields: decl.kind.fields(),
            tuple: matches!(decl.kind, ast::StructKind::Tuple(_)),
            unit: matches!(decl.kind, ast::StructKind::Unit),
            fields: Vec::new(),
            fields_resolved: false,
            repr_c: decl.repr_c,
        });
        // One drop-hook slot per struct, filled in by register_drop_impl.
        self.drop_structs.push(None);
        self.insert_type_binding(module, &decl.name, DefRef::Struct(id), decl.name_span, vis);
    }

    fn register_union(&mut self, decl: &ast::UnionDecl) {
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_type_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            self.report_duplicate_type(&decl.name, decl.name_span, previous);
            return;
        }
        let id = self.unions.len();
        let prefix = self.module_prefix(module);
        let c_name = self.alloc_c_name(format!("{}{}", prefix, sanitize_c_ident(&decl.name)));
        self.unions.push(UnionInfo {
            name: decl.name.clone(),
            module,
            c_name,
            span: decl.span,
            decl_fields: decl.fields.clone(),
            fields: Vec::new(),
            fields_resolved: false,
        });
        self.insert_type_binding(module, &decl.name, DefRef::Union(id), decl.name_span, vis);
    }

    fn register_enum(&mut self, decl: &EnumDecl) {
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_type_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            self.report_duplicate_type(&decl.name, decl.name_span, previous);
            return;
        }
        let enum_field_types: Vec<(TypeExpr, Span)> = decl
            .variants
            .iter()
            .flat_map(|variant| variant.fields.iter().cloned())
            .map(|ty| {
                let span = ty.span();
                (ty, span)
            })
            .collect();
        self.check_decl_field_lifetimes(&decl.generics, &enum_field_types);
        let prefix = self.module_prefix(module);
        let base = format!("{}{}", prefix, sanitize_c_ident(&decl.name));
        let type_generics = only_type_generics(&decl.generics);
        if !type_generics.is_empty() {
            self.validate_generic_params(&type_generics);
            let def_id = self.generic_enums.len();
            self.generic_enums.push(GEnumDef {
                name: decl.name.clone(),
                generics: type_generics,
                decl: decl.clone(),
                instances: HashMap::new(),
                module,
                c_name_base: base,
            });
            self.insert_type_binding(
                module,
                &decl.name,
                DefRef::GenericEnum(def_id),
                decl.name_span,
                vis,
            );
            return;
        }
        let id = self.enums.len();
        let c_name = self.alloc_c_name(base);
        self.enums.push(EnumInfo {
            name: decl.name.clone(),
            module,
            c_name,
            generic: None,
            span: decl.span,
            decl_variants: decl.variants.clone(),
            variants: Vec::new(),
            variants_resolved: false,
        });
        // One drop-hook slot per enum, filled in by register_drop_impl.
        self.drop_enums.push(None);
        self.insert_type_binding(module, &decl.name, DefRef::Enum(id), decl.name_span, vis);
    }

    /// Validate the lifetimes written on struct or enum fields (v2.2).
    ///
    /// A reference field must carry a named lifetime declared by the item
    /// (E0106 when missing, E0261 when undeclared). Declared but unused lifetime
    /// parameters are reported with E0392 for user code; the standard library is
    /// exempt so that forward-looking declarations do not surface as internal
    /// errors.
    fn check_decl_field_lifetimes(
        &mut self,
        generics: &[ast::GenericParam],
        field_types: &[(TypeExpr, Span)],
    ) {
        let declared = declared_lifetimes(generics);
        let mut used: Vec<String> = Vec::new();
        for (ty, _span) in field_types {
            self.check_field_lifetime_ty(ty, &declared, &mut used);
        }
        if self.collecting_origin.is_prelude() {
            return;
        }
        for param in generics.iter().filter(|param| param.kind.is_lifetime()) {
            if !used.contains(&param.name) {
                self.error_code(
                    format!("lifetime parameter '{}' is never used", param.name),
                    param.name_span,
                    "E0392",
                );
            }
        }
    }

    fn check_field_lifetime_ty(
        &mut self,
        ty: &TypeExpr,
        declared: &[String],
        used: &mut Vec<String>,
    ) {
        match ty {
            TypeExpr::Ref {
                mutable,
                lifetime,
                inner,
                span,
            } => {
                let _ = mutable;
                match lifetime {
                    None => {
                        self.error_code_note(
                            "missing lifetime specifier".to_string(),
                            *span,
                            "E0106",
                            "this reference field needs a named lifetime parameter; declare it on the type and write it on the field, for example struct Item<'a> { field: &'a T }"
                                .to_string(),
                        );
                    }
                    Some(lifetime) if lifetime.name == "static" => {
                        self.error_code_note(
                            "the 'static lifetime is not supported yet".to_string(),
                            lifetime.span,
                            "E0498",
                            "use a named lifetime parameter declared by the type".to_string(),
                        );
                    }
                    Some(lifetime) if lifetime.name == "_" => {
                        self.error_code(
                            "missing lifetime specifier: write a named lifetime parameter"
                                .to_string(),
                            lifetime.span,
                            "E0106",
                        );
                    }
                    Some(lifetime) => {
                        if !declared.contains(&lifetime.name) {
                            self.error_code(
                                format!("use of undeclared lifetime name '{}'", lifetime.name),
                                lifetime.span,
                                "E0261",
                            );
                        } else if !used.contains(&lifetime.name) {
                            used.push(lifetime.name.clone());
                        }
                    }
                }
                self.check_field_lifetime_ty(inner, declared, used);
            }
            TypeExpr::Tuple { elems, .. } => {
                for elem in elems {
                    self.check_field_lifetime_ty(elem, declared, used);
                }
            }
            TypeExpr::Fn { params, ret, .. } => {
                for param in params {
                    self.check_field_lifetime_ty(param, declared, used);
                }
                self.check_field_lifetime_ty(ret, declared, used);
            }
            TypeExpr::Array { elem, .. } | TypeExpr::Slice { elem, .. } => {
                self.check_field_lifetime_ty(elem, declared, used);
            }
            TypeExpr::Path { generics, .. } => {
                for arg in generics {
                    self.check_field_lifetime_ty(arg, declared, used);
                }
            }
            TypeExpr::Dyn(trait_ref) => {
                for arg in &trait_ref.args {
                    self.check_field_lifetime_ty(arg, declared, used);
                }
            }
            TypeExpr::Ptr { inner, .. } => {
                self.check_field_lifetime_ty(inner, declared, used);
            }
            TypeExpr::Lifetime(lifetime) => {
                // A lifetime used only as a type argument (Row<'a>) still
                // counts as a use of the parameter. The same rules that apply
                // to a direct reference field apply here: 'static storage is
                // not supported, '_ is missing, and an undeclared name is
                // E0261. resolve_ty reports a lifetime in a non-argument
                // position separately.
                if lifetime.name == "static" {
                    self.error_code_note(
                        "the 'static lifetime is not supported yet".to_string(),
                        lifetime.span,
                        "E0498",
                        "use a named lifetime parameter declared by the type".to_string(),
                    );
                } else if lifetime.name == "_" {
                    self.error_code(
                        "missing lifetime specifier: write a named lifetime parameter".to_string(),
                        lifetime.span,
                        "E0106",
                    );
                } else if !declared.contains(&lifetime.name) {
                    self.error_code(
                        format!("use of undeclared lifetime name '{}'", lifetime.name),
                        lifetime.span,
                        "E0261",
                    );
                } else if !used.contains(&lifetime.name) {
                    used.push(lifetime.name.clone());
                }
            }
        }
    }

    /// Validate the shape of a generic parameter list (duplicate names E0403).
    pub fn validate_generic_params(&mut self, generics: &[ast::GenericParam]) {
        let mut seen: HashMap<String, Span> = HashMap::new();
        for param in generics {
            if let Some(previous) = seen.get(&param.name) {
                let previous = *previous;
                let diag = Diagnostic::error(
                    format!(
                        "the name '{}' is already used for a generic parameter",
                        param.name
                    ),
                    param.name_span,
                )
                .with_code("E0403")
                .with_label(previous, format!("previous use of '{}' here", param.name));
                self.diagnostics.push(diag);
            }
            seen.insert(param.name.clone(), param.name_span);
        }
    }

    /// Reject the reserved method names drop and clone in inherent impls.
    fn check_method_name_reserved(&mut self, _type_name: &str, func: &FnDecl) {
        if func.name == "drop" {
            self.error_at(
                "the method name 'drop' is reserved for the Drop trait; rename the method"
                    .to_string(),
                func.name_span,
            );
        } else if func.name == "clone" {
            self.error_at(
                "the method name 'clone' is reserved: clone is derived automatically for every type"
                    .to_string(),
                func.name_span,
            );
        }
    }

    fn register_alias(&mut self, decl: &TypeAliasDecl) {
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_type_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            self.report_duplicate_type(&decl.name, decl.name_span, previous);
            return;
        }
        if !decl.generics.is_empty() {
            self.error_code(
                "type aliases cannot be generic".to_string(),
                decl.name_span,
                "E0001",
            );
        }
        let id = self.aliases.len();
        self.aliases.push(AliasInfo {
            name: decl.name.clone(),
            module,
            span: decl.span,
            target: decl.ty.clone(),
            resolved: None,
            resolving: false,
        });
        self.insert_type_binding(module, &decl.name, DefRef::Alias(id), decl.name_span, vis);
    }

    fn register_free_fn(&mut self, decl: &FnDecl) {
        if decl.is_extern && !self.collecting_origin.is_prelude() {
            self.error_code_note(
                "extern function declarations are only allowed in the standard library"
                    .to_string(),
                decl.name_span,
                "E0001",
                "extern functions belong to the standard library; user code cannot declare new intrinsics"
                    .to_string(),
            );
        }
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_value_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            self.report_duplicate_fn(decl, previous);
            return;
        }
        let prefix = self.module_prefix(module);
        let base = format!("{}lsaca_fn_{}", prefix, sanitize_c_ident(&decl.name));
        // Lifetimes are erased; only type parameters make a function generic.
        let type_generics = only_type_generics(&decl.generics);
        if !type_generics.is_empty() {
            self.validate_generic_params(&type_generics);
            let def_id = self.generic_fns.len();
            self.generic_fns.push(GFnDef {
                name: decl.name.clone(),
                name_span: decl.name_span,
                span: decl.span,
                generics: type_generics,
                decl: decl.clone(),
                owner: GenericOwner::Free,
                instances: HashMap::new(),
                origin: self.collecting_origin,
                module,
                c_name_base: base,
                display_base: decl.name.clone(),
            });
            self.insert_value_binding(
                module,
                &decl.name,
                DefRef::GenericFn(def_id),
                decl.name_span,
                vis,
            );
            return;
        }
        let id = self.fns.len();
        let c_name = self.alloc_c_name(base);
        self.fns.push(FnInfo {
            name: decl.name.clone(),
            display: decl.name.clone(),
            c_name,
            module,
            vis: vis.clone(),
            decl: decl.clone(),
            origin: self.collecting_origin,
            generic: None,
            deferred_span: None,
            self_ty: None,
            instantiation_depth: 0,
            owner: None,
            self_kind: None,
            extern_abi: None,
            is_unsafe: decl.is_unsafe || intrinsic_is_unsafe(&decl.name),
            sig: None,
            checked: None,
            param_cnames: Vec::new(),
            name_span: decl.name_span,
            span: decl.span,
        });
        self.insert_value_binding(module, &decl.name, DefRef::Fn(id), decl.name_span, vis);
    }

    /// Register a function declared in an extern "C" block. The declaration is
    /// bodyless, non-generic, has no receiver, and its generated C name is the
    /// declared symbol verbatim (codegen adds the asm-label indirection).
    fn register_extern_fn(&mut self, abi: &str, abi_span: Span, decl: &FnDecl) {
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_value_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            self.report_duplicate_fn(decl, previous);
            return;
        }
        if abi != "C" {
            self.error_code(
                format!("unsupported extern ABI '{}'; only \"C\" is supported", abi),
                abi_span,
                "E0001",
            );
            return;
        }
        let mut valid = true;
        if !only_type_generics(&decl.generics).is_empty() {
            self.error_code(
                "extern \"C\" functions cannot be generic".to_string(),
                decl.name_span,
                "E0001",
            );
            valid = false;
        }
        if decl.self_kind.is_some() {
            self.error_code(
                "extern \"C\" functions cannot take a self receiver".to_string(),
                decl.name_span,
                "E0001",
            );
            valid = false;
        }
        if decl.body.is_some() {
            self.error_code(
                "extern \"C\" functions cannot have a body; they name a platform symbol"
                    .to_string(),
                decl.name_span,
                "E0001",
            );
            valid = false;
        }
        if !valid {
            return;
        }
        let id = self.fns.len();
        self.fns.push(FnInfo {
            name: decl.name.clone(),
            display: decl.name.clone(),
            c_name: decl.name.clone(),
            module,
            vis: vis.clone(),
            decl: decl.clone(),
            origin: self.collecting_origin,
            generic: None,
            deferred_span: None,
            self_ty: None,
            instantiation_depth: 0,
            owner: None,
            self_kind: None,
            extern_abi: Some(crate::hir::ExternAbi::C),
            is_unsafe: true,
            sig: None,
            checked: None,
            param_cnames: Vec::new(),
            name_span: decl.name_span,
            span: decl.span,
        });
        self.insert_value_binding(module, &decl.name, DefRef::Fn(id), decl.name_span, vis);
    }

    fn report_duplicate_fn(&mut self, decl: &FnDecl, previous_span: Span) {
        let diag = Diagnostic::error(
            format!("the name '{}' is defined multiple times", decl.name),
            decl.name_span,
        )
        .with_code("E0428")
        .with_label(
            previous_span,
            format!("previous definition of '{}' here", decl.name),
        );
        self.diagnostics.push(diag);
    }

    fn register_impl(&mut self, block: &ImplBlock) {
        // Unions are plain C value types with no methods, no trait impls and no
        // Drop. Reject the whole block before the generic/trait machinery, which
        // would otherwise report the generic E0118 "not a struct or enum".
        // Only look at an impl without type generics: resolving Option<T> or
        // Vec<T> here has no generic environment yet and would report E0412
        // for every standard-library generic impl before it is registered.
        if only_type_generics(&block.generics).is_empty()
            && let Some(ITy::Union(union_id)) = self.resolve_ty(&block.ty, None)
        {
            let union_name = self.union_name(union_id);
            self.error_code_note(
                format!("union {} cannot have impl blocks", union_name),
                block.ty_span,
                "E0773",
                "unions are plain C value types; write free functions over the union instead"
                    .to_string(),
            );
            return;
        }
        // v2.2 erases lifetimes: an impl block over lifetime parameters only
        // is a plain impl for its (non-generic) target type.
        let impl_generics = only_type_generics(&block.generics);
        self.validate_impl_generics(&impl_generics);
        self.reject_generic_methods(block);
        if let Some(trait_ref) = &block.trait_name {
            match trait_ref.name.as_str() {
                "Drop" => {
                    if impl_generics.is_empty() {
                        if let Some(owner) = self.resolve_impl_target(block) {
                            self.register_drop_impl(block, owner, trait_ref);
                        }
                    } else {
                        self.register_generic_drop_impl(block, trait_ref);
                    }
                }
                "Copy" | "Clone" => self.error_code(
                    format!(
                        "the trait '{}' is derived automatically; remove this impl block",
                        trait_ref.name
                    ),
                    trait_ref.span,
                    "E0119",
                ),
                _ => self.register_trait_impl_block(block, trait_ref),
            }
            return;
        }
        if !impl_generics.is_empty()
            || self.impl_target_builtin_kind(block).is_some()
            || self.impl_target_unsized_builtin_kind(block)
        {
            self.register_generic_inherent_impl(block);
            return;
        }
        let owner = match self.resolve_impl_target(block) {
            Some(owner) => owner,
            None => return,
        };
        for func in &block.fns {
            let type_name = self.type_name(owner);
            self.check_method_name_reserved(&type_name, func);
            let key = (owner, func.name.clone());
            if let Some(previous) = self.methods.get(&key) {
                let previous_span = self.fns[*previous].name_span;
                let diag = Diagnostic::error(
                    format!("duplicate definitions with name '{}'", func.name),
                    func.name_span,
                )
                .with_code("E0592")
                .with_label(
                    previous_span,
                    format!("previous definition of '{}' here", func.name),
                );
                self.diagnostics.push(diag);
                continue;
            }
            let display = format!("{}::{}", type_name, func.name);
            let prefix = self.module_prefix(self.current_module);
            let c_name = self.alloc_c_name(format!(
                "{}lsaca_fn_{}_{}",
                prefix,
                sanitize_c_ident(&type_name),
                sanitize_c_ident(&func.name)
            ));
            let id = self.fns.len();
            let module = self.current_module;
            let vis = self.item_visibility(&func.vis);
            self.fns.push(FnInfo {
                name: func.name.clone(),
                display,
                c_name,
                module,
                vis,
                decl: func.clone(),
                origin: self.collecting_origin,
                generic: None,
                deferred_span: None,
                self_ty: None,
                instantiation_depth: 0,
                owner: Some(owner),
                self_kind: func.self_kind,
                extern_abi: None,
                is_unsafe: func.is_unsafe,
                sig: None,
                checked: None,
                param_cnames: Vec::new(),
                name_span: func.name_span,
                span: func.span,
            });
            self.methods.insert(key, id);
        }
    }

    /// Register a generic inherent impl block; its methods are instantiated on
    /// demand when a method or associated function is used.
    fn register_generic_inherent_impl(&mut self, block: &ImplBlock) {
        if !self.impl_target_is_user_type(block)
            && self.impl_target_builtin_kind(block).is_none()
            && !self.impl_target_unsized_builtin_kind(block)
        {
            self.report_invalid_impl_target(block);
            return;
        }
        let impl_generics = only_type_generics(&block.generics);
        let impl_id = self.impls.len();
        let mut methods = Vec::new();
        let prefix = self.module_prefix(self.current_module);
        for func in &block.fns {
            self.check_method_name_reserved(&block.ty_name, func);
            let gfn_id = self.register_generic_method(
                impl_id,
                &impl_generics,
                func,
                GenericOwner::InherentImpl(impl_id),
                format!(
                    "{}lsaca_fn_{}_{}",
                    prefix,
                    sanitize_c_ident(&block.ty_name),
                    sanitize_c_ident(&func.name)
                ),
                format!("{}::{}", block.ty_name, func.name),
            );
            methods.push(ImplMethod {
                name: func.name.clone(),
                gfn_id,
            });
        }
        self.impls.push(ImplInfo {
            id: impl_id,
            module: self.current_module,
            generics: impl_generics,
            self_ty: block.ty.clone(),
            trait_ref: None,
            methods,
            span: block.span,
            late_checked: true,
        });
    }

    /// Register "impl Drop for Generic<T>"; the drop hook is instantiated for
    /// every concrete instance of the generic type.
    fn register_generic_drop_impl(&mut self, block: &ImplBlock, trait_ref: &TraitRef) {
        if !self.impl_target_is_user_type(block) {
            self.report_invalid_impl_target(block);
            return;
        }
        let type_name = block.ty_name.clone();
        if !trait_ref.args.is_empty() {
            self.error_code(
                format!(
                    "trait Drop takes 0 type arguments but {} were supplied",
                    trait_ref.args.len()
                ),
                trait_ref.span,
                "E0107",
            );
            return;
        }
        let method = match block.fns.as_slice() {
            [method] if method.name == "drop" => method,
            _ => {
                self.error_at(
                    format!(
                        "impl Drop for {} must define exactly one method named 'drop'",
                        type_name
                    ),
                    trait_ref.span,
                );
                return;
            }
        };
        let mut valid = true;
        let takes_self = method.self_kind == Some(SelfKind::RefMut)
            && method.params.len() == 1
            && method.params[0].name == "self";
        if !takes_self {
            self.error_at(
                format!(
                    "the 'drop' method must take '&mut self' as its only parameter (impl Drop for {})",
                    type_name
                ),
                method.name_span,
            );
            valid = false;
        }
        if !returns_unit(method) {
            let span = method
                .ret
                .as_ref()
                .map(|ret| ret.span())
                .unwrap_or(method.name_span);
            self.error_at(
                format!(
                    "the 'drop' method must return unit (impl Drop for {})",
                    type_name
                ),
                span,
            );
            valid = false;
        }
        if !valid {
            return;
        }
        let impl_generics = only_type_generics(&block.generics);
        let impl_id = self.impls.len();
        let prefix = self.module_prefix(self.current_module);
        let gfn_id = self.register_generic_method(
            impl_id,
            &impl_generics,
            method,
            GenericOwner::TraitImpl(impl_id),
            format!("{}lsaca_fn_Drop_{}", prefix, sanitize_c_ident(&type_name)),
            "Drop::drop".to_string(),
        );
        self.impls.push(ImplInfo {
            id: impl_id,
            module: self.current_module,
            generics: impl_generics,
            self_ty: block.ty.clone(),
            trait_ref: Some(trait_ref.clone()),
            methods: vec![ImplMethod {
                name: method.name.clone(),
                gfn_id,
            }],
            span: block.span,
            late_checked: true,
        });
    }

    /// Validate "impl Drop for Type" and record the drop hook for the type.
    fn register_drop_impl(&mut self, block: &ImplBlock, owner: TypeKey, trait_ref: &TraitRef) {
        let type_name = self.type_name(owner);
        let method = match block.fns.as_slice() {
            [method] if method.name == "drop" => method,
            _ => {
                self.error_at(
                    format!(
                        "impl Drop for {} must define exactly one method named 'drop'",
                        type_name
                    ),
                    trait_ref.span,
                );
                return;
            }
        };
        let mut valid = true;
        let takes_self = method.self_kind == Some(SelfKind::RefMut)
            && method.params.len() == 1
            && method.params[0].name == "self";
        if !takes_self {
            self.error_at(
                format!(
                    "the 'drop' method must take '&mut self' as its only parameter (impl Drop for {})",
                    type_name
                ),
                method.name_span,
            );
            valid = false;
        }
        if !returns_unit(method) {
            let span = method
                .ret
                .as_ref()
                .map(|ret| ret.span())
                .unwrap_or(method.name_span);
            self.error_at(
                format!(
                    "the 'drop' method must return unit (impl Drop for {})",
                    type_name
                ),
                span,
            );
            valid = false;
        }
        if !valid {
            return;
        }
        let previous_hook = match owner {
            TypeKey::Struct(id) => self.drop_structs[id],
            TypeKey::Enum(id) => self.drop_enums[id],
        };
        if let Some(previous) = previous_hook {
            let previous_span = self.fns[previous].span;
            let diag = Diagnostic::error(
                format!(
                    "conflicting implementations of trait 'Drop' for type '{}'",
                    type_name
                ),
                trait_ref.span,
            )
            .with_code("E0119")
            .with_label(previous_span, "first implementation here".to_string());
            self.diagnostics.push(diag);
            return;
        }
        // The hook is a normal function so its body is checked and lowered, but
        // it is deliberately absent from the method table: user code cannot
        // call it directly.
        let hook = self.push_impl_fn(owner, method);
        match owner {
            TypeKey::Struct(id) => self.drop_structs[id] = Some(hook),
            TypeKey::Enum(id) => self.drop_enums[id] = Some(hook),
        }
    }

    /// Allocate the FnInfo for a function declared in an impl block. Whether it
    /// becomes reachable as a method is up to the caller.
    fn push_impl_fn(&mut self, owner: TypeKey, func: &FnDecl) -> usize {
        let type_name = self.type_name(owner);
        let display = format!("{}::{}", type_name, func.name);
        let prefix = self.module_prefix(self.current_module);
        let c_name = self.alloc_c_name(format!(
            "{}lsaca_fn_{}_{}",
            prefix,
            sanitize_c_ident(&type_name),
            sanitize_c_ident(&func.name)
        ));
        let id = self.fns.len();
        let module = self.current_module;
        let vis = self.item_visibility(&func.vis);
        self.fns.push(FnInfo {
            name: func.name.clone(),
            display,
            c_name,
            module,
            vis,
            decl: func.clone(),
            origin: self.collecting_origin,
            generic: None,
            deferred_span: None,
            self_ty: None,
            instantiation_depth: 0,
            owner: Some(owner),
            self_kind: func.self_kind,
            extern_abi: None,
            is_unsafe: func.is_unsafe,
            sig: None,
            checked: None,
            param_cnames: Vec::new(),
            name_span: func.name_span,
            span: func.span,
        });
        id
    }

    fn register_const(&mut self, decl: &ast::ConstDecl) {
        let module = self.current_module;
        let vis = self.item_visibility(&decl.vis);
        if let Some(previous) = self
            .lookup_value_in(module, &decl.name)
            .map(|binding| binding.span)
        {
            let diag = Diagnostic::error(
                format!("the name '{}' is defined multiple times", decl.name),
                decl.name_span,
            )
            .with_code("E0428")
            .with_label(
                previous,
                format!("previous definition of '{}' here", decl.name),
            );
            self.diagnostics.push(diag);
            return;
        }
        let id = self.consts.len();
        let prefix = self.module_prefix(module);
        let c_name = self.alloc_c_name(format!(
            "{}lsaca_const_{}",
            prefix,
            sanitize_c_ident(&decl.name)
        ));
        self.consts.push(ConstItem {
            decl: decl.clone(),
            c_name,
            module,
            state: ConstState::Unresolved,
        });
        self.insert_value_binding(module, &decl.name, DefRef::Const(id), decl.name_span, vis);
    }

    pub fn alloc_c_name(&mut self, base: String) -> String {
        if self.used_c_names.insert(base.clone()) {
            return base;
        }
        loop {
            self.c_name_counter += 1;
            let candidate = format!("{}_{}", base, self.c_name_counter);
            if self.used_c_names.insert(candidate.clone()) {
                return candidate;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Type name resolution
    // -----------------------------------------------------------------------

    /// Whether the target of an impl block names a user-defined struct or
    /// enum. Builtin types (`String`, `Vec<T>`, tuples, ...) can never be impl
    /// targets: they cannot gain inherent methods or trait implementations.
    pub fn impl_target_is_user_type(&mut self, block: &ImplBlock) -> bool {
        let TypeExpr::Path {
            name, name_span, ..
        } = &block.ty
        else {
            return false;
        };
        let name_span = *name_span;
        let binding = if !name.contains("::") {
            self.lookup_type_scoped(name)
        } else {
            let parts: Vec<&str> = name.split("::").collect();
            let segments: Vec<(String, Span)> = parts[..parts.len() - 1]
                .iter()
                .map(|segment| ((*segment).to_string(), name_span))
                .collect();
            let Some((module, consumed)) = self.resolve_leading_modules(&segments, false) else {
                return false;
            };
            if consumed != segments.len() {
                return false;
            }
            self.lookup_type_in(module, parts[parts.len() - 1])
        };
        match binding {
            Some(binding) => matches!(
                binding.def,
                DefRef::Struct(_)
                    | DefRef::Enum(_)
                    | DefRef::GenericStruct(_)
                    | DefRef::GenericEnum(_)
            ),
            None => false,
        }
    }

    /// The builtin type targeted by an impl block, when the standard library
    /// implements one of its marker types. Only the standard library may write
    /// impls for builtin types; user crates keep E0118.
    pub fn impl_target_builtin_kind(&mut self, block: &ImplBlock) -> Option<BuiltinTypeKind> {
        if !self.collecting_origin.is_prelude() {
            return None;
        }
        let TypeExpr::Path {
            name, name_span, ..
        } = &block.ty
        else {
            return None;
        };
        let name_span = *name_span;
        let binding = if !name.contains("::") {
            self.lookup_type_scoped(name)
        } else {
            let parts: Vec<&str> = name.split("::").collect();
            let segments: Vec<(String, Span)> = parts[..parts.len() - 1]
                .iter()
                .map(|segment| ((*segment).to_string(), name_span))
                .collect();
            let (module, consumed) = self.resolve_leading_modules(&segments, false)?;
            if consumed != segments.len() {
                return None;
            }
            self.lookup_type_in(module, parts[parts.len() - 1])
        };
        if let Some(binding) = binding
            && let DefRef::BuiltinType(kind) = binding.def
        {
            return Some(kind);
        }
        BuiltinTypeKind::from_name(name.rsplit("::").next().unwrap_or(name))
    }

    /// Is the impl block targeting one of the unsized builtin types, `[T]` or
    /// `str`? Only the standard library may write such impls; user crates keep
    /// E0118.
    pub fn impl_target_unsized_builtin_kind(&mut self, block: &ImplBlock) -> bool {
        if !self.collecting_origin.is_prelude() {
            return false;
        }
        match &block.ty {
            TypeExpr::Slice { .. } => true,
            TypeExpr::Path { name, generics, .. } => generics.is_empty() && name == "str",
            _ => false,
        }
    }

    /// Report an impl block whose target is not a user-defined struct or enum.
    pub fn report_invalid_impl_target(&mut self, block: &ImplBlock) {
        self.error_code(
            format!(
                "impl target must be a struct or enum type defined in this program, found {}",
                block.ty.describe()
            ),
            block.ty_span,
            "E0118",
        );
    }

    pub fn resolve_impl_target(&mut self, block: &ImplBlock) -> Option<TypeKey> {
        let resolved = self.resolve_ty(&block.ty, None);
        match resolved {
            Some(ITy::Struct(id)) => Some(TypeKey::Struct(id)),
            Some(ITy::Enum(id)) => Some(TypeKey::Enum(id)),
            Some(_) => {
                self.report_invalid_impl_target(block);
                None
            }
            None => None,
        }
    }

    pub fn resolve_ty(&mut self, ty: &TypeExpr, self_key: Option<TypeKey>) -> Option<ITy> {
        match ty {
            TypeExpr::Path {
                name,
                name_span,
                generics,
            } => {
                // Lifetimes are erased and may be elided: `View<'_>`, `View<'a>`
                // and `View` name the same type, so only type arguments reach
                // the arity checks and the instantiation logic.
                let filtered;
                let generics = if generics
                    .iter()
                    .any(|arg| matches!(arg, TypeExpr::Lifetime(_)))
                {
                    filtered = only_type_args(generics);
                    &filtered[..]
                } else {
                    generics
                };
                self.resolve_type_path(name, *name_span, generics, self_key)
            }
            TypeExpr::Tuple { elems, .. } => {
                let mut resolved = Vec::with_capacity(elems.len());
                for elem in elems {
                    resolved.push(self.resolve_ty(elem, self_key)?);
                }
                Some(ITy::tuple(resolved))
            }
            TypeExpr::Fn { params, ret, .. } => {
                let mut resolved_params = Vec::with_capacity(params.len());
                for param in params {
                    resolved_params.push(self.resolve_ty(param, self_key)?);
                }
                let resolved_ret = self.resolve_ty(ret, self_key)?;
                Some(ITy::function(resolved_params, resolved_ret))
            }
            TypeExpr::Ref { mutable, inner, .. } => {
                let resolved = self.resolve_ty(inner, self_key)?;
                Some(ITy::Ref {
                    mutable: *mutable,
                    inner: Box::new(resolved),
                })
            }
            TypeExpr::Ptr { mutable, inner, .. } => {
                let resolved = self.resolve_ty(inner, self_key)?;
                if resolved.is_unsized() {
                    self.error_code(
                        format!(
                            "raw pointers require a sized pointee; found {}",
                            self.describe_resolved(&resolved)
                        ),
                        inner.span(),
                        "E0001",
                    );
                    return None;
                }
                Some(ITy::Ptr {
                    mutable: *mutable,
                    inner: Box::new(resolved),
                })
            }
            TypeExpr::Dyn(trait_ref) => self.resolve_dyn_type(trait_ref),
            TypeExpr::Slice { elem, .. } => {
                let resolved = self.resolve_ty(elem, self_key)?;
                Some(ITy::slice(resolved))
            }
            TypeExpr::Array { elem, len, span: _ } => {
                let resolved = self.resolve_ty(elem, self_key)?;
                let len = self.array_len_value(len, "the array length")?;
                Some(ITy::array(resolved, len))
            }
            TypeExpr::Lifetime(lifetime) => {
                self.error_code(
                    format!(
                        "lifetime '{}' is only allowed as a generic argument",
                        lifetime.name
                    ),
                    lifetime.span,
                    "E0106",
                );
                None
            }
        }
    }

    /// Resolve a trait-object type, dyn Trait or dyn Trait<Args>.
    ///
    /// The trait object is registered with the checker (object safety, method
    /// signatures) and the returned [ITy::Dyn] stores its index.
    fn resolve_dyn_type(&mut self, trait_ref: &crate::ast::TraitRef) -> Option<ITy> {
        let Some(trait_id) = self.lookup_trait(&trait_ref.name) else {
            self.error_code(
                format!("cannot find trait '{}' in this scope", trait_ref.name),
                trait_ref.name_span,
                "E0405",
            );
            return None;
        };
        let trait_args = only_type_args(&trait_ref.args);
        let expected = self.traits[trait_id].generics.len();
        if trait_args.len() != expected {
            self.error_code(
                format!(
                    "trait {} takes {} type argument{} but {} were supplied",
                    trait_ref.name,
                    expected,
                    if expected == 1 { "" } else { "s" },
                    trait_args.len()
                ),
                trait_ref.span,
                "E0107",
            );
            return None;
        }
        let mut args = Vec::with_capacity(trait_args.len());
        for arg in &trait_args {
            args.push(self.resolve_ty(arg, None)?);
        }
        let object = self.register_trait_object(trait_id, args, trait_ref.span);
        Some(ITy::dynamic(object))
    }

    fn resolve_type_path(
        &mut self,
        name: &str,
        span: Span,
        generics: &[TypeExpr],
        self_key: Option<TypeKey>,
    ) -> Option<ITy> {
        // Generic parameters in scope shadow every type name.
        if name != "Self"
            && let Some(ty) = self.lookup_generic_env(name)
        {
            if !generics.is_empty() {
                self.error_code(
                    format!("generic parameter '{}' does not take type arguments", name),
                    span,
                    "E0107",
                );
            }
            return Some(ty);
        }
        match name {
            "Self" => {
                if let Some(ty) = self.lookup_generic_env("Self") {
                    return Some(ty);
                }
                match self_key {
                    Some(TypeKey::Struct(id)) => Some(ITy::Struct(id)),
                    Some(TypeKey::Enum(id)) => Some(ITy::Enum(id)),
                    None => {
                        self.error_at(
                            "Self is only available inside an impl block".to_string(),
                            span,
                        );
                        None
                    }
                }
            }
            "()" => {
                if generics.is_empty() {
                    Some(ITy::Unit)
                } else {
                    self.arity_error(0, span, generics.len());
                    None
                }
            }
            "bool" => self.simple_type(span, generics, ITy::bool_()),
            "char" => self.simple_type(span, generics, ITy::char_()),
            "String" => self.simple_type(span, generics, ITy::string()),
            "str" => self.simple_type(span, generics, ITy::str_()),
            "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "isize" | "usize" => {
                match crate::types::IntTy::from_name(name) {
                    Some(int_ty) => self.simple_type(span, generics, ITy::Int(int_ty)),
                    None => None,
                }
            }
            "f32" | "f64" => match crate::types::FloatTy::from_name(name) {
                Some(float_ty) => self.simple_type(span, generics, ITy::Float(float_ty)),
                None => None,
            },
            "Vec" | "Rc" | "Box" | "Option" | "MaybeUninit" => {
                if generics.len() != 1 {
                    self.arity_error(1, span, generics.len());
                    return None;
                }
                let inner = self.resolve_ty(&generics[0], self_key)?;
                if name == "MaybeUninit" && inner.is_unsized() {
                    self.error_code(
                        format!(
                            "MaybeUninit requires a sized type argument; found {}",
                            self.describe_resolved(&inner)
                        ),
                        span,
                        "E0001",
                    );
                    return None;
                }
                match name {
                    "Vec" => Some(ITy::vec(inner)),
                    "Rc" => Some(ITy::rc(inner)),
                    "Box" => Some(ITy::box_(inner)),
                    "MaybeUninit" => Some(ITy::maybe_uninit(inner)),
                    _ => Some(ITy::option(inner)),
                }
            }
            "Result" => {
                if generics.len() != 2 {
                    self.arity_error(2, span, generics.len());
                    return None;
                }
                let ok = self.resolve_ty(&generics[0], self_key)?;
                let err = self.resolve_ty(&generics[1], self_key)?;
                Some(ITy::result(ok, err))
            }
            "HashMap" => {
                if generics.len() != 2 {
                    self.arity_error(2, span, generics.len());
                    return None;
                }
                let key = self.resolve_ty(&generics[0], self_key)?;
                let value = self.resolve_ty(&generics[1], self_key)?;
                // Only the written key is validated here: this path also
                // resolves impl self types and generic signatures, and
                // validating the value would report a duplicate E0498 against
                // the standard-library declaration. The value is checked at
                // value positions and at the creation site.
                self.validate_hash_map_key_type(&key, span);
                Some(ITy::hash_map(key, value))
            }
            _ => self.resolve_user_type_path(name, span, generics, self_key),
        }
    }

    /// Resolve a struct, enum, type alias or trait named by a path that is
    /// either a single identifier or a double-colon qualified module path.
    fn resolve_user_type_path(
        &mut self,
        name: &str,
        span: Span,
        generics: &[TypeExpr],
        self_key: Option<TypeKey>,
    ) -> Option<ITy> {
        let parts: Vec<&str> = name.split("::").collect();
        let binding = if parts.len() == 1 {
            match self.lookup_type_scoped(name) {
                Some(binding) => binding,
                None => return self.report_unresolved_type(name, span),
            }
        } else {
            let segments: Vec<(String, Span)> = parts[..parts.len() - 1]
                .iter()
                .map(|segment| ((*segment).to_string(), span))
                .collect();
            let Some((module, consumed)) = self.resolve_leading_modules(&segments, true) else {
                return self.report_unresolved_type(name, span);
            };
            if consumed != segments.len() {
                let missing = &parts[consumed];
                let path = self.module_path_string(module);
                self.error_code(
                    format!("could not find '{}' in '{}'", missing, path),
                    span,
                    "E0433",
                );
                return None;
            }
            let item = parts[parts.len() - 1];
            match self.lookup_type_in(module, item) {
                Some(binding) => binding,
                None => return self.report_unresolved_type(name, span),
            }
        };
        if !self.check_binding_visible(&binding, span) {
            return None;
        }
        self.type_binding_to_ty(name, &binding, span, generics, self_key)
    }

    fn type_binding_to_ty(
        &mut self,
        name: &str,
        binding: &Binding,
        span: Span,
        generics: &[TypeExpr],
        self_key: Option<TypeKey>,
    ) -> Option<ITy> {
        match binding.def {
            DefRef::Alias(id) => {
                if !generics.is_empty() {
                    self.error_at(
                        format!("type alias '{}' does not take type arguments", name),
                        span,
                    );
                }
                self.ensure_alias(id)
            }
            DefRef::GenericStruct(def_id) => {
                self.instantiate_generic_struct_path(def_id, generics, self_key, span)
            }
            DefRef::Struct(id) => {
                if !generics.is_empty() {
                    self.error_at(
                        format!("struct '{}' does not take type arguments", name),
                        span,
                    );
                }
                Some(ITy::Struct(id))
            }
            DefRef::GenericEnum(def_id) => {
                self.instantiate_generic_enum_path(def_id, generics, self_key, span)
            }
            DefRef::Enum(id) => {
                if !generics.is_empty() {
                    self.error_at(
                        format!("enum '{}' does not take type arguments", name),
                        span,
                    );
                }
                Some(ITy::Enum(id))
            }
            DefRef::Union(id) => {
                if !generics.is_empty() {
                    self.error_at(
                        format!("union '{}' does not take type arguments", name),
                        span,
                    );
                }
                Some(ITy::Union(id))
            }
            DefRef::BuiltinType(kind) => {
                let expected = kind.arity();
                if generics.len() != expected {
                    self.error_code(
                        format!(
                            "builtin type {} takes {} type argument{} but {} were supplied",
                            name,
                            expected,
                            if expected == 1 { "" } else { "s" },
                            generics.len()
                        ),
                        span,
                        "E0107",
                    );
                    return None;
                }
                let mut args = Vec::with_capacity(generics.len());
                for arg in generics {
                    args.push(self.resolve_ty(arg, self_key)?);
                }
                kind.resolve(&args)
            }
            DefRef::Trait(_) => {
                self.error_code(
                    format!(
                        "trait ({}) cannot be used as a type; trait objects are not supported",
                        name
                    ),
                    span,
                    "E0412",
                );
                None
            }
            DefRef::Fn(_) | DefRef::GenericFn(_) | DefRef::Const(_) => {
                self.report_unresolved_type(name, span)
            }
        }
    }

    fn report_unresolved_type(&mut self, name: &str, span: Span) -> Option<ITy> {
        let mut diag =
            Diagnostic::error(format!("cannot find type '{}' in this scope", name), span)
                .with_code("E0412");
        let last = name.rsplit("::").next().unwrap_or(name);
        if let Some(suggestion) = self.suggest_type_name(last) {
            diag = diag.with_note(format!("did you mean '{}'?", suggestion));
        }
        self.diagnostics.push(diag);
        None
    }

    fn instantiate_generic_struct_path(
        &mut self,
        def_id: usize,
        generics: &[TypeExpr],
        self_key: Option<TypeKey>,
        span: Span,
    ) -> Option<ITy> {
        let def = self.generic_structs.get(def_id)?.clone();
        let arity = def.generics.len();
        if generics.len() != arity {
            self.error_code(
                format!(
                    "struct {} takes {} type argument{} but {} were supplied",
                    def.name,
                    arity,
                    if arity == 1 { "" } else { "s" },
                    generics.len()
                ),
                span,
                "E0107",
            );
            return None;
        }
        let mut args = Vec::with_capacity(arity);
        for expr in generics {
            let resolved = self.resolve_ty(expr, self_key)?;
            args.push(self.infer.resolve(&resolved));
        }
        // Keep an instance open while a deferred generic signature mentions it:
        // a later constraint (an expected type, a turbofish) may still determine
        // its arguments. Anywhere else the arguments must be named now.
        if args.iter().any(|arg| self.ty_has_open_args(arg)) {
            if let Some(&id) = def.instances.get(&args) {
                return Some(ITy::Struct(id));
            }
            if self.defer_open_instances {
                return self
                    .instantiate_struct_open(def_id, args, span)
                    .map(ITy::Struct);
            }
        }
        let mut normalized = Vec::with_capacity(arity);
        let mut unresolved = false;
        for (arg, expr) in args.iter().zip(generics.iter()) {
            match self.normalize_instance_arg(arg) {
                Some(arg) => normalized.push(arg),
                None => {
                    if self.probing {
                        normalized.push(self.infer.fresh_var());
                    } else {
                        self.error_code(
                            "type annotations needed".to_string(),
                            expr.span(),
                            "E0282",
                        );
                        unresolved = true;
                    }
                }
            }
        }
        if unresolved {
            return None;
        }
        if self.probing && normalized.iter().any(|arg| matches!(arg, ITy::Var(_))) {
            return Some(self.infer.fresh_var());
        }
        self.instantiate_struct(def_id, normalized, span)
            .map(ITy::Struct)
    }

    fn instantiate_generic_enum_path(
        &mut self,
        def_id: usize,
        generics: &[TypeExpr],
        self_key: Option<TypeKey>,
        span: Span,
    ) -> Option<ITy> {
        let def = self.generic_enums.get(def_id)?.clone();
        let arity = def.generics.len();
        if generics.len() != arity {
            self.error_code(
                format!(
                    "enum {} takes {} type argument{} but {} were supplied",
                    def.name,
                    arity,
                    if arity == 1 { "" } else { "s" },
                    generics.len()
                ),
                span,
                "E0107",
            );
            return None;
        }
        let mut args = Vec::with_capacity(arity);
        let mut unresolved = false;
        for expr in generics {
            let resolved = self.resolve_ty(expr, self_key)?;
            match self.normalize_instance_arg(&resolved) {
                Some(arg) => args.push(arg),
                None => {
                    if self.probing {
                        args.push(self.infer.fresh_var());
                    } else {
                        self.error_code(
                            "type annotations needed".to_string(),
                            expr.span(),
                            "E0282",
                        );
                        unresolved = true;
                    }
                }
            }
        }
        if unresolved {
            return None;
        }
        if self.probing && args.iter().any(|arg| matches!(arg, ITy::Var(_))) {
            return Some(self.infer.fresh_var());
        }
        self.instantiate_enum(def_id, args, span).map(ITy::Enum)
    }

    fn arity_error(&mut self, expected: usize, span: Span, found: usize) {
        self.error_at(
            format!(
                "wrong number of type arguments: expected {}, found {}",
                expected, found
            ),
            span,
        );
    }

    fn simple_type(&mut self, span: Span, generics: &[TypeExpr], ty: ITy) -> Option<ITy> {
        if !generics.is_empty() {
            self.arity_error(0, span, generics.len());
            return None;
        }
        Some(ty)
    }

    pub fn suggest_type_name(&self, name: &str) -> Option<String> {
        let mut candidates = self.type_names_scoped();
        candidates.sort_unstable();
        // Internal standard-library names are not a part of the language the
        // user writes: never suggest one.
        let candidates: Vec<&str> = candidates
            .iter()
            .map(|candidate| candidate.as_str())
            .filter(|candidate| !candidate.starts_with("__lsaca_"))
            .collect();
        closest_name(name, &candidates)
    }

    pub fn ensure_alias(&mut self, id: usize) -> Option<ITy> {
        if let Some(resolved) = &self.aliases[id].resolved {
            return Some(resolved.clone());
        }
        if self.aliases[id].resolving {
            let name = self.aliases[id].name.clone();
            let span = self.aliases[id].span;
            self.error_at(
                format!("cycle detected when expanding type alias '{}'", name),
                span,
            );
            let placeholder = self.infer.fresh_var();
            self.aliases[id].resolved = Some(placeholder.clone());
            return Some(placeholder);
        }
        let previous_module = self.current_module;
        self.current_module = self.aliases[id].module;
        self.aliases[id].resolving = true;
        let target = self.aliases[id].target.clone();
        let resolved = self.resolve_ty(&target, None);
        self.aliases[id].resolving = false;
        self.current_module = previous_module;
        if let Some(ty) = &resolved {
            self.aliases[id].resolved = Some(ty.clone());
        }
        resolved
    }

    pub fn ensure_struct_fields(&mut self, id: usize) {
        if self.structs[id].fields_resolved {
            return;
        }
        let previous_module = self.current_module;
        self.current_module = self.structs[id].module;
        self.structs[id].fields_resolved = true;
        let previous_allow_ref_storage = self.allow_ref_storage;
        if self.modules[self.structs[id].module].origin.is_prelude() {
            // Iterator adapter structs declared by the standard library hold
            // references in their upstream-iterator fields and buffers. User
            // structs never take this path, so E0498 still applies to them.
            self.allow_ref_storage = true;
        }
        let module = self.structs[id].module;
        let decl_fields = self.structs[id].decl_fields.clone();
        let mut fields: Vec<StructField> = Vec::with_capacity(decl_fields.len());
        let mut seen: HashMap<String, Span> = HashMap::new();
        for field in &decl_fields {
            if let Some(previous) = seen.get(&field.name) {
                let previous = *previous;
                let diag = Diagnostic::error(
                    format!("field '{}' is already declared", field.name),
                    field.name_span,
                )
                .with_code("E0124")
                .with_label(
                    previous,
                    format!("previous declaration of '{}' here", field.name),
                );
                self.diagnostics.push(diag);
                continue;
            }
            seen.insert(field.name.clone(), field.name_span);
            let _ = self.resolve_visibility_target(module, &field.vis, field.name_span);
            let ty = match self.resolve_ty(&field.ty, None) {
                Some(ty) => ty,
                None => self.infer.fresh_var(),
            };
            self.validate_field_type(&ty, field.name_span);
            fields.push(StructField {
                name: field.name.clone(),
                name_span: field.name_span,
                ty,
            });
        }
        self.structs[id].fields = fields;
        self.allow_ref_storage = previous_allow_ref_storage;
        self.current_module = previous_module;
    }

    pub fn ensure_enum_variants(&mut self, id: usize) {
        if self.enums[id].variants_resolved {
            return;
        }
        let previous_module = self.current_module;
        self.current_module = self.enums[id].module;
        self.enums[id].variants_resolved = true;
        let decl_variants = self.enums[id].decl_variants.clone();
        let enum_name = self.enums[id].name.clone();
        let mut variants: Vec<VariantInfo> = Vec::with_capacity(decl_variants.len());
        let mut seen: HashMap<String, Span> = HashMap::new();
        for variant in &decl_variants {
            if let Some(previous) = seen.get(&variant.name) {
                let previous = *previous;
                let diag = Diagnostic::error(
                    format!(
                        "variant '{}' is defined multiple times in enum '{}'",
                        variant.name, enum_name
                    ),
                    variant.name_span,
                )
                .with_code("E0428")
                .with_label(
                    previous,
                    format!("previous definition of '{}' here", variant.name),
                );
                self.diagnostics.push(diag);
                continue;
            }
            seen.insert(variant.name.clone(), variant.name_span);
            let mut fields = Vec::with_capacity(variant.fields.len());
            for field in &variant.fields {
                let field_span = field.span();
                match self.resolve_ty(field, None) {
                    Some(ty) => {
                        self.validate_field_type(&ty, field_span);
                        fields.push(ty);
                    }
                    None => {
                        let placeholder = self.infer.fresh_var();
                        fields.push(placeholder);
                    }
                }
            }
            variants.push(VariantInfo {
                name: variant.name.clone(),
                span: variant.name_span,
                fields,
            });
        }
        self.enums[id].variants = variants;
        self.current_module = previous_module;
    }

    pub fn ensure_union_fields(&mut self, id: usize) {
        if self.unions[id].fields_resolved {
            return;
        }
        let previous_module = self.current_module;
        self.current_module = self.unions[id].module;
        self.unions[id].fields_resolved = true;
        let decl_fields = self.unions[id].decl_fields.clone();
        let union_name = self.unions[id].name.clone();
        let mut fields: Vec<UnionField> = Vec::with_capacity(decl_fields.len());
        let mut seen: HashMap<String, Span> = HashMap::new();
        for field in &decl_fields {
            if let Some(previous) = seen.get(&field.name) {
                let previous = *previous;
                let diag = Diagnostic::error(
                    format!(
                        "field '{}' is defined multiple times in union '{}'",
                        field.name, union_name
                    ),
                    field.name_span,
                )
                .with_code("E0124")
                .with_label(previous, "previous definition here".to_string());
                self.diagnostics.push(diag);
                continue;
            }
            seen.insert(field.name.clone(), field.name_span);
            let ty = match self.resolve_ty(&field.ty, None) {
                Some(ty) => ty,
                None => self.infer.fresh_var(),
            };
            let ty = self.infer.resolve(&ty);
            if !self.union_field_allowed(&ty) {
                self.error_code_note(
                    format!(
                        "field '{}' of union '{}' has type {}, which cannot be stored in a union",
                        field.name,
                        union_name,
                        self.describe_resolved(&ty)
                    ),
                    field.name_span,
                    "E0772",
                    "union fields must be FFI-safe scalars, raw pointers, unions or #[repr(C)] structs"
                        .to_string(),
                );
            }
            fields.push(UnionField {
                name: field.name.clone(),
                name_span: field.name_span,
                ty,
            });
        }
        self.unions[id].fields = fields;
        self.current_module = previous_module;
    }

    /// Whether a type may be a union field: FFI-safe scalar, raw pointer,
    /// union, or a #[repr(C)] struct whose own fields are all FFI-safe.
    fn union_field_allowed(&self, ty: &ITy) -> bool {
        match ty {
            ITy::Bool | ITy::Char | ITy::Int(_) | ITy::Float(_) | ITy::Ptr { .. } => true,
            ITy::Union(_) => true,
            ITy::Struct(id) => {
                self.structs[*id].repr_c
                    && self.structs[*id]
                        .fields
                        .iter()
                        .all(|field| self.ffi_safe(&self.infer.resolve(&field.ty)))
            }
            _ => false,
        }
    }

    /// FFI-safe types per RFC 0005: C scalars, raw pointers, references to
    /// FFI-safe types, unions, and repr(C) structs with FFI-safe fields.
    pub fn ffi_safe(&self, ty: &ITy) -> bool {
        match ty {
            ITy::Unit | ITy::Bool | ITy::Char | ITy::Int(_) | ITy::Float(_) | ITy::Ptr { .. } => {
                true
            }
            ITy::Ref { inner, .. } => self.ffi_safe(inner),
            ITy::Union(_) => true,
            ITy::Struct(id) => {
                self.structs[*id].repr_c
                    && self.structs[*id]
                        .fields
                        .iter()
                        .all(|field| self.ffi_safe(&self.infer.resolve(&field.ty)))
            }
            _ => false,
        }
    }

    pub fn resolve_all_types(&mut self) {
        for id in 0..self.aliases.len() {
            let _ = self.ensure_alias(id);
        }
        for id in 0..self.structs.len() {
            self.ensure_struct_fields(id);
        }
        for id in 0..self.enums.len() {
            self.ensure_enum_variants(id);
        }
        for id in 0..self.unions.len() {
            self.ensure_union_fields(id);
        }
        self.check_recursive_types();
        for id in 0..self.fns.len() {
            self.resolve_fn_sig(id);
        }
        self.build_unit_variants();
    }

    pub fn resolve_fn_sig(&mut self, id: usize) {
        if self.fns[id].sig.is_some() {
            return;
        }
        let previous_module = self.current_module;
        self.current_module = self.fns[id].module;
        let origin = self.fns[id].origin;
        let diagnostics_before = self.diagnostics.len();
        let decl = self.fns[id].decl.clone();
        let owner = self.fns[id].owner;
        let mut params: Vec<ITy> = Vec::with_capacity(decl.params.len());
        let mut seen: HashMap<String, Span> = HashMap::new();
        for param in &decl.params {
            if let Some(previous) = seen.get(&param.name) {
                let previous = *previous;
                let diag = Diagnostic::error(
                    format!(
                        "identifier '{}' is bound more than once in this parameter list",
                        param.name
                    ),
                    param.name_span,
                )
                .with_label(
                    previous,
                    format!("previous definition of '{}' here", param.name),
                );
                self.diagnostics.push(diag);
            }
            seen.insert(param.name.clone(), param.name_span);
            let ty = match self.resolve_ty(&param.ty, owner) {
                Some(ty) => ty,
                None => self.infer.fresh_var(),
            };
            params.push(ty);
        }
        for (index, param) in decl.params.iter().enumerate() {
            if let Some(param_ty) = params.get(index).cloned() {
                self.validate_value_type(&param_ty, param.name_span);
            }
        }
        // A method receiver is a reference to the impl type, not the impl
        // type itself: inside the body `self` has type `&Self` or `&mut
        // Self`. Modeling that in the signature keeps `self` behaving like
        // any other reference value (match ergonomics, field auto-deref,
        // copies of `self` being non-owning) instead of pretending it is an
        // owned local.
        if let Some(kind) = decl.self_kind
            && let Some(receiver_ty) = params.first().cloned()
        {
            let mutable = match kind {
                SelfKind::Ref => Some(false),
                SelfKind::RefMut => Some(true),
                SelfKind::Value => None,
            };
            if let Some(mutable) = mutable {
                params[0] = ITy::Ref {
                    mutable,
                    inner: Box::new(receiver_ty),
                };
            }
        }
        let ret = match &decl.ret {
            Some(ret_ty) => match self.resolve_ty(ret_ty, owner) {
                Some(ty) => ty,
                None => self.infer.fresh_var(),
            },
            None => ITy::Unit,
        };
        if let Some(ret_ty) = &decl.ret {
            let ret_span = ret_ty.span();
            self.validate_value_type(&ret, ret_span);
        }
        if self.fns[id].extern_abi.is_some() {
            for (index, param) in decl.params.iter().enumerate() {
                if let Some(param_ty) = params.get(index) {
                    let param_ty = self.infer.resolve(param_ty);
                    if !self.ffi_safe(&param_ty) {
                        let described = self.describe_resolved(&param_ty);
                        self.error_code_note(
                            format!(
                                "parameter '{}' has type {}, which is not FFI-safe",
                                param.name, described
                            ),
                            param.name_span,
                            "E0770",
                            "extern \"C\" functions may only use C-compatible types: integers, floats, bool, char, raw pointers, references to FFI-safe types, unions and #[repr(C)] structs"
                                .to_string(),
                        );
                    }
                }
            }
            let ret_ty = self.infer.resolve(&ret);
            if !self.ffi_safe(&ret_ty) {
                let ret_span = decl
                    .ret
                    .as_ref()
                    .map(|ty| ty.span())
                    .unwrap_or(decl.name_span);
                let described = self.describe_resolved(&ret_ty);
                self.error_code_note(
                    format!("return type {} is not FFI-safe", described),
                    ret_span,
                    "E0770",
                    "extern \"C\" functions may only use C-compatible types: integers, floats, bool, char, raw pointers, references to FFI-safe types, unions and #[repr(C)] structs"
                        .to_string(),
                );
            }
        }
        if decl.self_kind.is_some() {
            match decl.params.first() {
                Some(receiver) if receiver.name == "self" => {
                    if let Some(owner_key) = owner {
                        let expected = match owner_key {
                            TypeKey::Struct(struct_id) => ITy::Struct(struct_id),
                            TypeKey::Enum(enum_id) => ITy::Enum(enum_id),
                        };
                        // The receiver is stored as `&Self`/`&mut Self`, so
                        // compare the pointee with the impl type.
                        let actual = self.infer.resolve(&params[0]);
                        let actual = self.peel_refs(&actual);
                        let expected = self.infer.resolve(&expected);
                        if actual != expected {
                            let owner_name = self.type_name(owner_key);
                            self.error_at(
                                format!("self type must match the impl type '{}'", owner_name),
                                receiver.name_span,
                            );
                        }
                    } else {
                        self.error_at(
                            "self parameter is only allowed in methods".to_string(),
                            receiver.name_span,
                        );
                    }
                }
                _ => {
                    self.error_at(
                        "self parameter must be the first parameter".to_string(),
                        decl.name_span,
                    );
                }
            }
        } else if decl.params.iter().any(|param| param.name == "self") {
            self.error_at(
                "self parameter is only allowed in methods".to_string(),
                decl.name_span,
            );
        }
        let mut ret_ref_source: Option<usize> = None;
        let ret_resolved = self.infer.resolve(&ret);
        // A return type borrows not only when it is a bare reference: an
        // aggregate with a reference field borrows too, so the elided lifetime
        // must be derived for it as well.
        let outer_mutable = matches!(&ret_resolved, ITy::Ref { mutable: true, .. });
        // An explicitly named lifetime on the return type names its source and
        // needs no elision rule (v2.2).
        let explicit_return_lifetime = decl
            .ret
            .as_ref()
            .map(has_explicit_lifetime)
            .unwrap_or(false);
        // A bare type parameter in return position is not a reference in the
        // written signature: with `T = &mut i64` the instantiated type borrows,
        // yet the value is simply moved out of an owned parameter. Elision rules
        // must not treat that as returning a reference from a shared source.
        let generic_param_return = decl
            .ret
            .as_ref()
            .map(|ty| type_is_bare_generic_param(ty, &decl.generics))
            .unwrap_or(false);
        let return_names_reference = decl.ret.as_ref().map(type_expr_has_ref).unwrap_or(false);
        if return_names_reference && !generic_param_return && self.type_borrows(&ret_resolved) {
            let mut sources: Vec<usize> = Vec::new();
            // Only `&self`/`&mut self` receivers borrow from a reference. A
            // by-value `self` owns the receiver, so returning a reference
            // derived from it would dangle; such a method must elide its
            // return lifetime from one of its own reference parameters instead.
            if matches!(decl.self_kind, Some(SelfKind::Ref) | Some(SelfKind::RefMut)) {
                sources.push(0);
            } else {
                for (index, param_ty) in params.iter().enumerate() {
                    let param_ty = param_ty.clone();
                    if self.type_borrows(&param_ty) {
                        sources.push(index);
                    }
                }
            }
            let ret_span = decl
                .ret
                .as_ref()
                .map(|ty| ty.span())
                .unwrap_or(decl.name_span);
            if sources.is_empty() {
                // An extern (or intrinsic) declaration may name its own
                // lifetime instead of borrowing from a parameter, like
                // Rust's `from_raw_parts<'a>(...) -> &'a T`: the contract is
                // the caller's to uphold, so there is no reference input to
                // derive the elided lifetime from. A safe function with no
                // reference input keeps the E0106 diagnostic below.
                if !(explicit_return_lifetime && decl.is_extern) {
                    let diag = Diagnostic::error("missing lifetime specifier".to_string(), ret_span)
                        .with_code("E0106")
                        .with_note(
                            "this function's return type contains a borrowed value, but there is no reference input to borrow from"
                                .to_string(),
                        );
                    self.diagnostics.push(diag);
                }
            } else if sources.len() > 1 && !explicit_return_lifetime {
                let diag = Diagnostic::error("missing lifetime specifier".to_string(), ret_span)
                    .with_code("E0106")
                    .with_note(
                        "this function's return type contains a borrowed value, but the signature does not say which parameter it is borrowed from"
                            .to_string(),
                    );
                self.diagnostics.push(diag);
            } else if sources.len() == 1 {
                let source = sources[0];
                ret_ref_source = Some(source);
                if outer_mutable {
                    let from_mutable = if source == 0 && decl.self_kind.is_some() {
                        matches!(decl.self_kind, Some(SelfKind::RefMut))
                    } else {
                        matches!(
                            self.infer.resolve(&params[source]),
                            ITy::Ref { mutable: true, .. }
                        )
                    };
                    if !from_mutable {
                        let diag = Diagnostic::error(
                            "cannot return a mutable reference from a shared reference source"
                                .to_string(),
                            ret_span,
                        )
                        .with_code("E0596")
                        .with_note(
                            "a &mut return type must borrow from a &mut parameter or from a &mut self receiver"
                                .to_string(),
                        );
                        self.diagnostics.push(diag);
                    }
                }
            }
        }
        let param_cnames = (0..params.len())
            .map(|index| format!("p{}", index))
            .collect();
        self.fns[id].sig = Some(FnSig {
            params,
            ret,
            ret_ref_source,
        });
        self.fns[id].param_cnames = param_cnames;
        if origin.is_prelude() {
            // Signature checking of an instantiated standard-library function
            // can rediscover a problem the user already sees at the call site
            // (for example a reference stored in a container). Those messages
            // carry standard-library spans, so report them as internal errors
            // without a source location; duplicate diagnostics are dropped by
            // the reporting layer, and a genuine library bug still surfaces.
            let collected = std::mem::replace(&mut self.diagnostics, Diagnostics::new());
            let mut items = collected.into_vec();
            let tail = items.split_off(diagnostics_before.min(items.len()));
            for diagnostic in items {
                self.diagnostics.push(diagnostic);
            }
            for diagnostic in tail {
                self.diagnostics
                    .push(crate::stdlib::internal_error(diagnostic));
            }
        }
        self.current_module = previous_module;
    }

    fn build_unit_variants(&mut self) {
        for module in &mut self.modules {
            module.unit_variants.clear();
        }
        for (enum_id, enum_info) in self.enums.iter().enumerate() {
            let module = enum_info.module;
            for (variant_index, variant) in enum_info.variants.iter().enumerate() {
                if variant.fields.is_empty() {
                    self.modules[module]
                        .unit_variants
                        .entry(variant.name.clone())
                        .or_default()
                        .push((enum_id, variant_index));
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // Layout checks
    // -----------------------------------------------------------------------

    fn check_recursive_types(&mut self) {
        let struct_count = self.structs.len();
        let enum_count = self.enums.len();
        let total = struct_count + enum_count + self.unions.len();
        let mut edges: Vec<Vec<usize>> = Vec::with_capacity(total);
        let mut spans: Vec<Span> = Vec::with_capacity(total);
        let mut names: Vec<String> = Vec::with_capacity(total);
        for info in &self.structs {
            spans.push(info.span);
            names.push(info.name.clone());
            let mut targets = Vec::new();
            for field in &info.fields {
                collect_size_edges(&field.ty, &mut targets, struct_count, enum_count);
            }
            targets.sort_unstable();
            targets.dedup();
            edges.push(targets);
        }
        for info in &self.enums {
            spans.push(info.span);
            names.push(info.name.clone());
            let mut targets = Vec::new();
            for variant in &info.variants {
                for field in &variant.fields {
                    collect_size_edges(field, &mut targets, struct_count, enum_count);
                }
            }
            targets.sort_unstable();
            targets.dedup();
            edges.push(targets);
        }
        for info in &self.unions {
            spans.push(info.span);
            names.push(info.name.clone());
            let mut targets = Vec::new();
            for field in &info.fields {
                collect_size_edges(&field.ty, &mut targets, struct_count, enum_count);
            }
            targets.sort_unstable();
            targets.dedup();
            edges.push(targets);
        }
        let mut states: Vec<u8> = vec![0; total];
        let mut reported: HashSet<usize> = HashSet::new();
        for start in 0..total {
            if states[start] == 0 {
                self.dfs_recursive(start, &edges, &mut states, &mut reported, &spans, &names);
            }
        }
    }

    fn dfs_recursive(
        &mut self,
        node: usize,
        edges: &[Vec<usize>],
        states: &mut [u8],
        reported: &mut HashSet<usize>,
        spans: &[Span],
        names: &[String],
    ) {
        states[node] = 1;
        for target in &edges[node] {
            match states[*target] {
                0 => self.dfs_recursive(*target, edges, states, reported, spans, names),
                1 if reported.insert(*target) => {
                    let name = names[*target].clone();
                    let span = spans[*target];
                    let diag = Diagnostic::error(
                            format!("recursive type '{}' has infinite size", name),
                            span,
                        )
                        .with_code("E0072")
                        .with_note(
                            "types cannot contain themselves by value; break the cycle with Box<T>, Rc<T> or Vec<T> (all are heap allocated)"
                                .to_string(),
                        );
                    self.diagnostics.push(diag);
                }
                _ => {}
            }
        }
        states[node] = 2;
    }
}

/// Whether a declaration has no return type or returns the unit tuple.
fn returns_unit(method: &FnDecl) -> bool {
    match &method.ret {
        None => true,
        Some(TypeExpr::Tuple { elems, .. }) => elems.is_empty(),
        Some(_) => false,
    }
}

fn collect_size_edges(ty: &ITy, out: &mut Vec<usize>, struct_count: usize, enum_count: usize) {
    match ty {
        ITy::Struct(id) => out.push(*id),
        ITy::Enum(id) => out.push(struct_count + *id),
        ITy::Union(id) => out.push(struct_count + enum_count + *id),
        ITy::Tuple(elems) => {
            for elem in elems {
                collect_size_edges(elem, out, struct_count, enum_count);
            }
        }
        ITy::Array(elem, _) | ITy::MaybeUninit(elem) => {
            collect_size_edges(elem, out, struct_count, enum_count);
        }
        ITy::Option(elem) => collect_size_edges(elem, out, struct_count, enum_count),
        ITy::Result(ok, err) => {
            collect_size_edges(ok, out, struct_count, enum_count);
            collect_size_edges(err, out, struct_count, enum_count);
        }
        _ => {}
    }
}

/// Find the closest candidate name (edit distance <= 2) for diagnostics.
pub fn closest_name<'a>(name: &str, candidates: &[&'a str]) -> Option<String> {
    let mut best: Option<(usize, &'a str)> = None;
    for candidate in candidates {
        if *candidate == name {
            continue;
        }
        let distance = edit_distance(name, candidate);
        if distance <= 2 {
            match best {
                Some((best_distance, _)) if best_distance <= distance => {}
                _ => best = Some((distance, candidate)),
            }
        }
    }
    best.map(|(_, candidate)| candidate.to_string())
}

fn edit_distance(lhs: &str, rhs: &str) -> usize {
    let lhs: Vec<char> = lhs.chars().collect();
    let rhs: Vec<char> = rhs.chars().collect();
    let mut previous: Vec<usize> = (0..=rhs.len()).collect();
    let mut current = vec![0usize; rhs.len() + 1];
    for i in 1..=lhs.len() {
        current[0] = i;
        for j in 1..=rhs.len() {
            let cost = if lhs[i - 1] == rhs[j - 1] { 0 } else { 1 };
            current[j] = (previous[j] + 1)
                .min(current[j - 1] + 1)
                .min(previous[j - 1] + cost);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[rhs.len()]
}
