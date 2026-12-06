//! Monomorphized type registry: C names, structure definitions, dependency
//! ordering and zero values.
//!
//! The registry is filled by a deterministic pre-pass over the HIR (structs,
//! enums, functions, closures and constants, in program order), so generated
//! type definitions never depend on hash map iteration order.

use std::collections::HashMap;

use crate::hir::{self, HExprKind, HFormatPartKind, HPatKind};
use crate::types::Ty;

use super::CodegenOptions;
use super::inline::InlinePlan;
use super::reachability::{self, Reachability};

/// Names of the user defined types, indexed by StructId / EnumId.
#[derive(Debug, Clone, Default)]
pub struct TypeNames {
    pub structs: Vec<String>,
    pub enums: Vec<String>,
    pub unions: Vec<String>,
}

/// The C name of a user defined type, without the generated `Ls` tag prefix.
///
/// The tag of a user type is `Ls` + this name. Two user visible type names
/// would collide with the tags of compiler generated types: `Unit` with the
/// tag of `()` (`LsUnit`) and `Str` with the tag of the `str` value
/// (`LsStr`). Every other primitive type name is reserved by the front end,
/// so only these two need a distinguishing suffix. All later uses go through
/// the same registry, which keeps definitions, field accesses and helper
/// names in sync.
fn user_type_c_name(name: &str) -> String {
    let sanitized = crate::codegen::util::sanitize_ident(name);
    if sanitized == "Unit" || sanitized == "Str" {
        format!("{}Value", sanitized)
    } else {
        sanitized
    }
}

/// C type of a const pointer to a pointee whose C type is `inner`.
///
/// When the pointee is itself a pointer, `const` must qualify that inner pointer
/// rather than the innermost scalar: `*const *mut i64` is `int64_t* const*`,
/// not `const int64_t**` (a pointer to pointer-to-const).
/// The parameter type of a generated debug helper.
///
/// Managed cells (Box and Rc) are passed as pointers; the helper only reads
/// them, so the pointee is const-qualified. This also lets a debug helper be
/// called with a reference to a managed cell, which is what formatting an
/// Option of a reference to a Box does.
pub(crate) fn debug_parameter_type(ty: &Ty, c_ty: &str) -> String {
    match ty {
        Ty::Box(_) | Ty::Rc(_) => format!("const {c_ty}"),
        _ => c_ty.to_string(),
    }
}

pub(crate) fn const_pointer_to(inner: &str) -> String {
    match inner.strip_suffix('*') {
        Some(prefix) => format!("{prefix}* const*"),
        None => format!("const {inner}*"),
    }
}

impl TypeNames {
    pub fn from_program(program: &hir::Program) -> TypeNames {
        TypeNames {
            // C identifiers come from `c_name`: monomorphized generic
            // instances ("Pair<i64>") only differ in their display names, so
            // mangling the display name would collide in generated C.
            structs: program.structs.iter().map(|s| s.c_name.clone()).collect(),
            enums: program.enums.iter().map(|e| e.c_name.clone()).collect(),
            unions: program.unions.iter().map(|u| u.c_name.clone()).collect(),
        }
    }

    fn user_struct(&self, index: usize) -> String {
        match self.structs.get(index) {
            Some(name) => user_type_c_name(name),
            None => format!("Struct{}", index),
        }
    }

    fn user_enum(&self, index: usize) -> String {
        match self.enums.get(index) {
            Some(name) => user_type_c_name(name),
            None => format!("Enum{}", index),
        }
    }

    fn user_union(&self, index: usize) -> String {
        match self.unions.get(index) {
            Some(name) => user_type_c_name(name),
            None => format!("Union{}", index),
        }
    }

    /// The Rust-like mangled name of a type, without the leading Ls prefix.
    pub fn mangle(&self, ty: &Ty) -> String {
        match ty {
            Ty::Unit => String::from("unit"),
            Ty::Bool => String::from("bool"),
            Ty::Int(int_ty) => int_ty.name().to_string(),
            Ty::Float(float_ty) => float_ty.name().to_string(),
            Ty::String => String::from("String"),
            Ty::Char => String::from("char"),
            Ty::Vec(elem) => format!("Vec_{}", self.mangle(elem)),
            Ty::Rc(elem) => format!("Rc_{}", self.mangle(elem)),
            Ty::Box(elem) => format!("Box_{}", self.mangle(elem)),
            Ty::Option(elem) => format!("Opt_{}", self.mangle(elem)),
            Ty::Result(ok, err) => format!("Res_{}_{}", self.mangle(ok), self.mangle(err)),
            Ty::Tuple(elems) => {
                let mut out = format!("Tup{}", elems.len());
                for elem in elems {
                    out.push('_');
                    out.push_str(&self.mangle(elem));
                }
                out
            }
            Ty::Ref { mutable, inner } => {
                let prefix = if *mutable { "RefMut" } else { "Ref" };
                format!("{}_{}", prefix, self.mangle(inner))
            }
            Ty::Fn(params, ret) => {
                let mut out = format!("Fn{}", params.len());
                for param in params {
                    out.push('_');
                    out.push_str(&self.mangle(param));
                }
                out.push_str("_to_");
                out.push_str(&self.mangle(ret));
                out
            }
            Ty::Struct(index) => self.user_struct(*index),
            Ty::Enum(index) => self.user_enum(*index),
            Ty::HashMap(key, value) => {
                format!("Map_{}_{}", self.mangle(key), self.mangle(value))
            }
            Ty::Slice(elem) => format!("Slice_{}", self.mangle(elem)),
            Ty::Array(elem, len) => format!("Array_{}_{}", self.mangle(elem), len),
            Ty::Str => String::from("Str"),
            Ty::Dyn(index) => format!("Dyn{}", index),
            Ty::Ptr { mutable, inner } => {
                let prefix = if *mutable { "PtrMut" } else { "PtrConst" };
                format!("{}_{}", prefix, self.mangle(inner))
            }
            Ty::MaybeUninit(inner) => format!("MaybeUninit_{}", self.mangle(inner)),
            Ty::Union(index) => self.user_union(*index),
        }
    }

    /// The C name of the generated struct that holds this compound type,
    /// without any pointer. Unlike `ctype` this is also usable for `Rc<T>`,
    /// whose `ctype` is a pointer to the generated cell.
    pub fn tag(&self, ty: &Ty) -> String {
        format!("Ls{}", self.mangle(ty))
    }

    /// The suffix of the generated helper family of a HashMap instantiation:
    /// the mangled key and value names joined by an underscore (for example
    /// `i64_String`). The helper names put it after the operation name, while
    /// `mangle` prefixes the whole map type with `Map_`.
    pub fn map_suffix(&self, ty: &Ty) -> Option<String> {
        match ty {
            Ty::HashMap(key, value) => Some(format!("{}_{}", self.mangle(key), self.mangle(value))),
            _ => None,
        }
    }

    /// The C type used to store a value of this type.
    pub fn ctype(&self, ty: &Ty) -> String {
        match ty {
            Ty::Unit => String::from("LsUnit"),
            Ty::Bool => String::from("bool"),
            Ty::Int(int_ty) => int_ty.c_type().to_string(),
            Ty::Float(float_ty) => float_ty.c_type().to_string(),
            Ty::String => String::from("LsString*"),
            Ty::Char => String::from("uint32_t"),
            // Rc, Box and HashMap values are pointers to managed cells.
            Ty::Rc(_) | Ty::Box(_) | Ty::HashMap(_, _) => format!("Ls{}*", self.mangle(ty)),
            // References are non-owning pointers to the referent value.
            //
            // The referent may already be const-qualified (a reference to a
            // reference). C forbids repeating the same qualifier and
            // -Wduplicate-decl-specifier (implied by -Wall) rejects it, so a
            // second const layer is only added when the referent is not
            // already const-qualified.
            Ty::Ref { inner, .. } if inner.is_unsized() => {
                // References to unsized values (slices, str, trait objects)
                // are fat structs stored by value: the reference adds no
                // extra pointer layer.
                format!("Ls{}", self.mangle(inner))
            }
            Ty::Ref { mutable, inner } => {
                let referent = self.ctype(inner);
                if *mutable || referent.starts_with("const ") {
                    format!("{}*", referent)
                } else {
                    format!("const {}*", referent)
                }
            }
            // Raw pointers are plain C pointers. Pointers to the unit type are
            // the C void pointers used by opaque FFI handles.
            Ty::Ptr { mutable, inner } if **inner == Ty::Unit => {
                if *mutable {
                    String::from("void*")
                } else {
                    String::from("const void*")
                }
            }
            Ty::Ptr { mutable, inner } => {
                let inner_ctype = self.ctype(inner);
                if *mutable {
                    format!("{}*", inner_ctype)
                } else {
                    const_pointer_to(&inner_ctype)
                }
            }
            // MaybeUninit<T> is represented by storage of exactly T. It is
            // never released or traced as a managed value.
            Ty::MaybeUninit(inner) => self.ctype(inner),
            // Unions are plain C unions, never pointer cells.
            Ty::Union(index) => self.user_union(*index),
            _ => format!("Ls{}", self.mangle(ty)),
        }
    }
}

/// What kind of C definition a monomorphized type needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeDef {
    /// Nothing is emitted; scalars and the unit type are plain C values.
    Scalar,
    /// LsString comes from the runtime header.
    Frozen,
    Struct(usize),
    Enum(usize),
    Vec(Ty),
    Rc(Ty),
    Box(Ty),
    Option(Ty),
    Result(Ty, Ty),
    Tuple(Vec<Ty>),
    Fn(Vec<Ty>, Ty),
    HashMap(Ty, Ty),
    /// A by-value fixed-size array: the element type and the length.
    Array(Ty, usize),
    /// A by-value fat slice struct, used for shared and mutable slices.
    Slice(Ty),
    /// The by-value fat string slice struct behind shared and mutable str refs.
    Str,
    /// The by-value fat trait object struct; the id indexes
    /// Program::trait_objects.
    Dyn(usize),
    /// A plain C union; the id indexes Program::unions.
    Union(usize),
}

impl TypeDef {
    pub fn is_emitted(&self) -> bool {
        !matches!(self, TypeDef::Scalar | TypeDef::Frozen)
    }
}

/// All monomorphized types of one program, in deterministic discovery order.
#[derive(Debug, Clone)]
pub struct TypeRegistry {
    names: TypeNames,
    order: Vec<Ty>,
    defs: HashMap<Ty, TypeDef>,
}

impl TypeRegistry {
    pub fn collect(
        program: &hir::Program,
        inline_plan: &InlinePlan,
        options: &CodegenOptions,
        reachability: &Reachability,
    ) -> TypeRegistry {
        let mut registry = TypeRegistry {
            names: TypeNames::from_program(program),
            order: Vec::new(),
            defs: HashMap::new(),
        };
        {
            let mut collector = Collector {
                program,
                inline_plan,
                options,
                reachability,
                registry: &mut registry,
            };
            collector.run();
        }
        registry
    }

    pub fn names(&self) -> &TypeNames {
        &self.names
    }

    pub fn order(&self) -> &[Ty] {
        &self.order
    }

    pub fn get(&self, ty: &Ty) -> Option<&TypeDef> {
        self.defs.get(ty)
    }

    pub fn ctype(&self, ty: &Ty) -> String {
        self.names.ctype(ty)
    }

    /// The C struct name of a compound type (no pointer, see `TypeNames::tag`).
    pub fn tag(&self, ty: &Ty) -> String {
        self.names.tag(ty)
    }

    /// True for types whose definition is emitted by codegen (not scalars and
    /// not the frozen runtime instantiations).
    pub fn needs_definition(&self, ty: &Ty) -> bool {
        match self.defs.get(ty) {
            Some(def) => def.is_emitted(),
            None => false,
        }
    }

    /// True for the instantiations whose struct layout comes from the runtime
    /// header (LsVec_String, LsOpt_String, LsRes_String_String, LsVec_char,
    /// LsOpt_char) and for LsString itself.
    pub fn is_frozen(&self, ty: &Ty) -> bool {
        matches!(
            ty,
            Ty::String | Ty::Vec(_) | Ty::Option(_) | Ty::Result(_, _)
        ) && self.frozen_name(ty)
    }

    fn frozen_name(&self, ty: &Ty) -> bool {
        // Unwrap the generic shape before testing, so that the check works even
        // for types that were not registered.
        match ty {
            Ty::Vec(elem) => **elem == Ty::String || (**elem).is_char(),
            Ty::Option(elem) => **elem == Ty::String || (**elem).is_char(),
            Ty::Result(ok, err) => **ok == Ty::String && **err == Ty::String,
            _ => false,
        }
    }

    /// Return the emitted type definitions in dependency order: a type whose
    /// fields are stored by value comes after those field types. Cycles (which
    /// a checked program cannot contain) are broken deterministically in
    /// discovery order.
    pub fn topological_order(&self, program: &hir::Program) -> Vec<Ty> {
        let mut order = Vec::new();
        let mut state: HashMap<Ty, u8> = HashMap::new();
        for ty in &self.order {
            if !self.needs_definition(ty) {
                continue;
            }
            self.visit_type(program, ty, &mut state, &mut order);
        }
        order
    }

    fn visit_type(
        &self,
        program: &hir::Program,
        ty: &Ty,
        state: &mut HashMap<Ty, u8>,
        order: &mut Vec<Ty>,
    ) {
        match state.get(ty).copied() {
            Some(2) => return,
            Some(1) => return, // dependency cycle: broken deterministically.
            _ => {}
        }
        state.insert(ty.clone(), 1);
        for dep in self.complete_dependencies(program, ty) {
            if self.needs_definition(&dep) {
                self.visit_type(program, &dep, state, order);
            }
        }
        state.insert(ty.clone(), 2);
        order.push(ty.clone());
    }

    /// Types that must be complete before this type can be defined. Heap
    /// indirection (vector buffers, function environments) does not need the
    /// pointee to be complete.
    pub fn complete_dependencies(&self, program: &hir::Program, ty: &Ty) -> Vec<Ty> {
        let mut deps = Vec::new();
        match ty {
            Ty::Struct(index) => {
                if let Some(item) = program.structs.get(*index) {
                    for field in &item.fields {
                        push_if_compound(&mut deps, &field.ty);
                    }
                }
            }
            Ty::Enum(index) => {
                if let Some(item) = program.enums.get(*index) {
                    for variant in &item.variants {
                        for field in &variant.fields {
                            push_if_compound(&mut deps, field);
                        }
                    }
                }
            }
            Ty::Option(elem) => push_if_compound(&mut deps, elem),
            Ty::Result(ok, err) => {
                push_if_compound(&mut deps, ok);
                push_if_compound(&mut deps, err);
            }
            Ty::Tuple(elems) => {
                for elem in elems {
                    push_if_compound(&mut deps, elem);
                }
            }
            Ty::Fn(params, ret) => {
                for param in params {
                    push_if_compound(&mut deps, param);
                }
                push_if_compound(&mut deps, ret);
            }
            Ty::Vec(_) => {}
            // Every element is stored by value, so the element type must be
            // complete before the array definition.
            Ty::Array(elem, _) => push_if_compound(&mut deps, elem),
            Ty::Rc(elem) | Ty::Box(elem) => push_if_compound(&mut deps, elem),
            // The map table stores keys and values in byte buffers, but the
            // generated accessor helpers pass keys and values by value, so
            // their definitions must be complete first.
            Ty::HashMap(key, value) => {
                push_if_compound(&mut deps, key);
                push_if_compound(&mut deps, value);
                // keys()/values() helpers return Vec<K>/Vec<V>, whose shells
                // are part of the emitted helpers even without direct use.
                push_if_compound(&mut deps, &Ty::vec((**key).clone()));
                push_if_compound(&mut deps, &Ty::vec((**value).clone()));
            }
            // Unions store their fields by value, at offset zero.
            Ty::Union(index) => {
                if let Some(item) = program.unions.get(*index) {
                    for field in &item.fields {
                        push_if_compound(&mut deps, &field.ty);
                    }
                }
            }
            // The storage has the layout of the wrapped type, so the wrapped
            // type's definition must be complete before it is used.
            Ty::MaybeUninit(inner) => push_if_compound(&mut deps, inner),
            // A raw pointer only needs the forward declaration of its pointee.
            Ty::Ptr { .. } => {}
            _ => {}
        }
        deps
    }
}

fn push_if_compound(deps: &mut Vec<Ty>, ty: &Ty) {
    // A reference to an unsized pointee is a by-value fat view in C: LsStr for
    // &str, LsSlice_T for &[T] and LsDyn_N for &dyn Trait. The reference itself
    // has no generated C type, but the view struct does, so the aggregate that
    // embeds the reference must be defined after the view. References to sized
    // types stay plain pointers and need only the forward declaration.
    let ty = match ty {
        Ty::Ref { inner, .. } if inner.is_unsized() => inner,
        _ => ty,
    };
    // Rc<T>, Box<T> and HashMap<K, V> are pointers to their managed cells, so a
    // value that contains one only needs the forward declaration of the cell,
    // never its complete definition. Scalars need no definition either. Every
    // other type is a by-value aggregate: even bitwise copyable ones (a tuple
    // of scalars, Option<i64>, a Copy user struct) need a complete definition
    // when stored inside another type, so they must stay in the graph.
    // MaybeUninit<T> is stored by value with the exact layout of T.
    if let Ty::MaybeUninit(inner) = ty {
        push_if_compound(deps, inner);
        return;
    }
    if ty.is_unit()
        || ty.is_bool()
        || ty.is_char()
        || ty.is_integer()
        || ty.is_float()
        || ty.is_rc()
        || ty.is_box()
        || ty.is_hash_map()
        || ty.is_ptr()
    {
        return;
    }
    if !deps.contains(ty) {
        deps.push(ty.clone());
    }
}

struct Collector<'a> {
    program: &'a hir::Program,
    /// Standard-library wrappers expanded at their call sites need no type
    /// registration: only their expanded intrinsic calls are emitted.
    inline_plan: &'a InlinePlan,
    /// Resolves spans to source files, so standard library items can be
    /// distinguished from user items.
    options: &'a CodegenOptions,
    /// Only reachable functions and closures are emitted, so only their types
    /// are registered.
    reachability: &'a Reachability,
    registry: &'a mut TypeRegistry,
}

impl<'a> Collector<'a> {
    fn run(&mut self) {
        let program = self.program;
        // User defined structs and enums are always registered (they may be
        // named by reachable code in ways this pass does not model: drop hooks,
        // debug formatting, monomorphized instances). Standard library types are
        // registered only when reachable code mentions them, so a program that
        // never touches an io error type does not emit its helpers. The loop
        // reaches a fixed point because registering a type can register the
        // types of its fields, which are then processed in the next round.
        let mut visited_structs = vec![false; program.structs.len()];
        let mut visited_enums = vec![false; program.enums.len()];
        loop {
            let mut progressed = false;
            for (index, item) in program.structs.iter().enumerate() {
                if visited_structs[index] {
                    continue;
                }
                let ty = Ty::Struct(index);
                if reachability::is_standard_library(self.options, item.span)
                    && self.registry.get(&ty).is_none()
                {
                    continue;
                }
                visited_structs[index] = true;
                self.visit_ty(&ty);
                for field in &item.fields {
                    self.visit_ty(&field.ty);
                }
                progressed = true;
            }
            for (index, item) in program.enums.iter().enumerate() {
                if visited_enums[index] {
                    continue;
                }
                let ty = Ty::Enum(index);
                if reachability::is_standard_library(self.options, item.span)
                    && self.registry.get(&ty).is_none()
                {
                    continue;
                }
                visited_enums[index] = true;
                self.visit_ty(&ty);
                for variant in &item.variants {
                    for field in &variant.fields {
                        self.visit_ty(field);
                    }
                }
                progressed = true;
            }
            if !progressed {
                break;
            }
        }
        // Union declarations are user visible types: register the union and
        // every field, including unions that are only named behind a pointer.
        for (index, item) in program.unions.iter().enumerate() {
            self.visit_ty(&Ty::Union(index));
            for field in &item.fields {
                self.visit_ty(&field.ty);
            }
        }
        for konst in &program.consts {
            self.visit_ty(&konst.ty);
        }
        for (index, function) in program.fns.iter().enumerate() {
            // Intrinsics never get a C definition; an expanded forwarding
            // wrapper only contributes its intrinsic call sites, so neither
            // registers its signature types or body.
            if function.intrinsic
                || self.inline_plan.is_inlined(index)
                || !self.reachability.is_reachable(index)
            {
                continue;
            }
            self.visit_ty(&function.ret);
            for param in &function.params {
                self.visit_ty(&param.ty);
            }
            self.visit_block(&function.body);
        }
        for closure in &program.closures {
            if !self.reachability.is_closure_reachable(closure.id) {
                continue;
            }
            self.visit_ty(&closure.ret);
            for param in &closure.params {
                self.visit_ty(&param.ty);
            }
            for capture in &closure.captures {
                self.visit_ty(&capture.ty);
            }
            self.visit_block(&closure.body);
        }
        // Trait objects register their fat value type; vtable signatures are
        // visited too so the emitted thunks can rely on the registry.
        for (index, object) in program.trait_objects.iter().enumerate() {
            self.visit_ty(&Ty::Dyn(index));
            for arg in &object.args {
                self.visit_ty(arg);
            }
            for method in &object.methods {
                self.visit_ty(&method.ret);
                for param in &method.params {
                    self.visit_ty(param);
                }
            }
        }
        for vtable in &program.vtables {
            self.visit_ty(&vtable.self_ty);
            // The clone slot of a vtable builds a fresh managed Box cell that
            // holds a deep copy of the concrete value, regardless of which
            // ownership container produced the trait object.
            self.visit_ty(&Ty::box_(vtable.self_ty.clone()));
        }
    }

    fn visit_ty(&mut self, ty: &Ty) {
        // References never get a generated definition: they are plain C
        // pointers. Still visit the referent so that the types it mentions get
        // registered even when they only appear behind a reference.
        if let Ty::Ref { inner, .. } = ty {
            self.visit_ty(inner);
            return;
        }
        if !self.registry.insert_ty(ty) {
            return;
        }
        match ty {
            Ty::Vec(elem) | Ty::Option(elem) | Ty::Rc(elem) | Ty::Box(elem) => self.visit_ty(elem),
            // Pointers and MaybeUninit storage do not add a generated C type,
            // but the pointee/wrapped type may still need its definition.
            Ty::Ptr { inner, .. } => self.visit_ty(inner),
            Ty::MaybeUninit(inner) => self.visit_ty(inner),
            Ty::Struct(index) => {
                if let Some(item) = self.program.structs.get(*index) {
                    for field in &item.fields {
                        self.visit_ty(&field.ty);
                    }
                }
            }
            Ty::Enum(index) => {
                if let Some(item) = self.program.enums.get(*index) {
                    for variant in &item.variants {
                        for field in &variant.fields {
                            self.visit_ty(field);
                        }
                    }
                }
            }
            Ty::Union(index) => {
                if let Some(item) = self.program.unions.get(*index) {
                    for field in &item.fields {
                        self.visit_ty(&field.ty);
                    }
                }
            }
            Ty::Result(ok, err) => {
                self.visit_ty(ok);
                self.visit_ty(err);
            }
            Ty::Tuple(elems) => {
                for elem in elems {
                    self.visit_ty(elem);
                }
            }
            Ty::Fn(params, ret) => {
                for param in params {
                    self.visit_ty(param);
                }
                self.visit_ty(ret);
            }
            Ty::HashMap(key, value) => {
                self.visit_ty(key);
                self.visit_ty(value);
                // The map helper family materialises keys()/values() as fresh
                // Vec<K>/Vec<V> cells even when the program never names those
                // vectors, so their definitions must exist unconditionally.
                self.visit_ty(&Ty::vec((**key).clone()));
                self.visit_ty(&Ty::vec((**value).clone()));
            }
            Ty::Slice(elem) => self.visit_ty(elem),
            Ty::Array(elem, _) => self.visit_ty(elem),
            // "str" and trait objects are unsized: they never name a type that
            // needs a C definition in this phase.
            Ty::Str | Ty::Dyn(_) => {}
            _ => {}
        }
    }

    fn visit_block(&mut self, block: &hir::HBlock) {
        for stmt in &block.stmts {
            match stmt {
                hir::HStmt::Let { pat, init, .. } => {
                    self.visit_pat(pat);
                    if let Some(init) = init {
                        self.visit_expr(init);
                    }
                }
                hir::HStmt::Expr(expr) => self.visit_expr(expr),
            }
        }
        if let Some(tail) = &block.tail {
            self.visit_expr(tail);
        }
    }

    fn visit_pat(&mut self, pat: &hir::HPat) {
        self.visit_ty(&pat.ty);
        match &pat.kind {
            HPatKind::Wild | HPatKind::Bind { .. } | HPatKind::Lit(_) => {}
            HPatKind::Tuple(parts) => {
                for part in parts {
                    self.visit_pat(part);
                }
            }
            HPatKind::Array(parts) => {
                for part in parts {
                    self.visit_pat(part);
                }
            }
            HPatKind::Slice { prefix, suffix, .. } => {
                for part in prefix.iter().chain(suffix.iter()) {
                    self.visit_pat(part);
                }
            }
            HPatKind::At { binding, pattern } => {
                self.visit_pat(binding);
                self.visit_pat(pattern);
            }
            HPatKind::Struct { fields, .. } => {
                for (_, part) in fields {
                    self.visit_pat(part);
                }
            }
            HPatKind::Enum { args, .. } => {
                for part in args {
                    self.visit_pat(part);
                }
            }
            HPatKind::OptionSome(inner)
            | HPatKind::ResultOk(inner)
            | HPatKind::ResultErr(inner) => {
                self.visit_pat(inner);
            }
            HPatKind::OptionNone => {}
            HPatKind::Or(parts) => {
                for part in parts {
                    self.visit_pat(part);
                }
            }
        }
    }

    fn visit_expr(&mut self, expr: &hir::HExpr) {
        self.visit_ty(&expr.ty);
        match &expr.kind {
            HExprKind::Lit(_) | HExprKind::ConstRef { .. } => {}
            HExprKind::Local { .. } | HExprKind::Capture { .. } | HExprKind::FnRef { .. } => {}
            HExprKind::Closure { captures, .. } => {
                for capture in captures {
                    self.visit_expr(capture);
                }
            }
            HExprKind::Call { callee, args } => {
                self.visit_expr(callee);
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::DirectCall { receiver, args, .. } => {
                if let Some(receiver) = receiver {
                    self.visit_expr(receiver);
                }
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::BuiltinMethod { receiver, args, .. } => {
                self.visit_expr(receiver);
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::BuiltinAssoc {
                args, type_args, ..
            } => {
                for arg in args {
                    self.visit_expr(arg);
                }
                for ty in type_args {
                    self.visit_ty(ty);
                }
            }
            HExprKind::BuiltinCall { args, .. } => {
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::Field { base, .. } => self.visit_expr(base),
            HExprKind::Index { base, index } => {
                self.visit_expr(base);
                self.visit_expr(index);
            }
            HExprKind::Unary { expr, .. }
            | HExprKind::Ref { expr, .. }
            | HExprKind::Deref { expr } => self.visit_expr(expr),
            HExprKind::Binary { lhs, rhs, .. } => {
                self.visit_expr(lhs);
                self.visit_expr(rhs);
            }
            HExprKind::Assign { target, value, .. } => {
                self.visit_expr(target);
                self.visit_expr(value);
            }
            HExprKind::Cast { expr } => self.visit_expr(expr),
            HExprKind::Block(block) => self.visit_block(block),
            HExprKind::If {
                cond,
                then_block,
                else_expr,
            } => {
                self.visit_expr(cond);
                self.visit_block(then_block);
                if let Some(else_expr) = else_expr {
                    self.visit_expr(else_expr);
                }
            }
            HExprKind::Match { scrutinee, arms } => {
                self.visit_expr(scrutinee);
                for arm in arms {
                    self.visit_pat(&arm.pat);
                    if let Some(guard) = &arm.guard {
                        self.visit_expr(guard);
                    }
                    self.visit_expr(&arm.body);
                }
            }
            HExprKind::Loop { body, .. } => self.visit_block(body),
            HExprKind::While { cond, body, .. } => {
                self.visit_expr(cond);
                self.visit_block(body);
            }
            HExprKind::ForRange {
                pat,
                start,
                end,
                body,
                ..
            } => {
                self.visit_pat(pat);
                self.visit_expr(start);
                self.visit_expr(end);
                self.visit_block(body);
            }
            HExprKind::ForVec { pat, vec, body, .. } => {
                self.visit_pat(pat);
                self.visit_expr(vec);
                self.visit_block(body);
            }
            HExprKind::ForIter {
                iter, pat, body, ..
            } => {
                self.visit_expr(iter);
                self.visit_pat(pat);
                self.visit_block(body);
            }
            HExprKind::StructLit { fields, .. } => {
                for (_, value) in fields {
                    self.visit_expr(value);
                }
            }
            HExprKind::UnionLit { value, .. } => self.visit_expr(value),
            HExprKind::Tuple(elems) | HExprKind::VecLit { elems } | HExprKind::Array { elems } => {
                for elem in elems {
                    self.visit_expr(elem);
                }
            }
            HExprKind::ArrayRepeat { value, .. } => self.visit_expr(value),
            HExprKind::VecRepeat { value, count } => {
                self.visit_expr(value);
                self.visit_expr(count);
            }
            HExprKind::EnumLit { args, .. } => {
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::OptionSome(inner)
            | HExprKind::ResultOk(inner)
            | HExprKind::ResultErr(inner) => self.visit_expr(inner),
            HExprKind::OptionNone => {}
            HExprKind::Format { parts } => {
                for part in parts {
                    if let HFormatPartKind::Arg { expr, .. } = &part.kind {
                        self.visit_expr(expr);
                    }
                }
            }
            HExprKind::Macro(call) => {
                for part in &call.parts {
                    if let HFormatPartKind::Arg { expr, .. } = &part.kind {
                        self.visit_expr(expr);
                    }
                }
                for arg in &call.args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::Break { value, .. } => {
                if let Some(value) = value {
                    self.visit_expr(value);
                }
            }
            HExprKind::Continue { .. } => {}
            HExprKind::Return(value) => {
                if let Some(value) = value {
                    self.visit_expr(value);
                }
            }
            HExprKind::DynCoerce { value, .. } => self.visit_expr(value),
            HExprKind::DynCall { object, args, .. } => {
                self.visit_expr(object);
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            HExprKind::Slice {
                base, start, end, ..
            } => {
                self.visit_expr(base);
                if let Some(start) = start {
                    self.visit_expr(start);
                }
                if let Some(end) = end {
                    self.visit_expr(end);
                }
            }
        }
    }
}

// Type registration lives in its own impl block so the struct definition
// above stays readable.
impl TypeRegistry {
    fn insert_ty(&mut self, ty: &Ty) -> bool {
        if self.defs.contains_key(ty) {
            return false;
        }
        let def = match ty {
            Ty::Unit | Ty::Bool | Ty::Char | Ty::Int(_) | Ty::Float(_) => TypeDef::Scalar,
            Ty::String => TypeDef::Frozen,
            Ty::Struct(index) => TypeDef::Struct(*index),
            Ty::Enum(index) => TypeDef::Enum(*index),
            Ty::Vec(elem) => TypeDef::Vec((**elem).clone()),
            Ty::Rc(elem) => TypeDef::Rc((**elem).clone()),
            Ty::Box(elem) => TypeDef::Box((**elem).clone()),
            Ty::Option(elem) => TypeDef::Option((**elem).clone()),
            Ty::Result(ok, err) => TypeDef::Result((**ok).clone(), (**err).clone()),
            Ty::Tuple(elems) => TypeDef::Tuple(elems.clone()),
            Ty::Fn(params, ret) => TypeDef::Fn(params.clone(), (**ret).clone()),
            Ty::HashMap(key, value) => TypeDef::HashMap((**key).clone(), (**value).clone()),
            // References are never registered through `insert_ty`; they have no
            // generated definition. This arm only keeps the match exhaustive.
            Ty::Ref { .. } => TypeDef::Scalar,
            // Raw pointers and MaybeUninit storage are plain C values; their
            // pointee/wrapped type is registered separately.
            Ty::Ptr { .. } | Ty::MaybeUninit(_) => TypeDef::Scalar,
            Ty::Union(index) => TypeDef::Union(*index),
            Ty::Slice(elem) => TypeDef::Slice((**elem).clone()),
            Ty::Array(elem, len) => TypeDef::Array((**elem).clone(), *len),
            Ty::Str => TypeDef::Str,
            Ty::Dyn(index) => TypeDef::Dyn(*index),
        };
        self.order.push(ty.clone());
        self.defs.insert(ty.clone(), def);
        true
    }
}

/// C name of a struct field (also used for enum payload structs).
pub fn field_cname(name: &str) -> String {
    // Tuple structs name their fields after the declaration position ("0",
    // "1", ...), which identifiers cannot spell. Mapping those names onto the
    // same positional field name tuple element access uses keeps the struct
    // definition, literals, field access, patterns and generated helpers in
    // agreement. Named struct fields can never collide because identifiers
    // cannot start with a digit.
    if let Some(index) = positional_field_index(name) {
        return positional_field(index);
    }
    format!("f_{}", crate::codegen::util::sanitize_ident(name))
}

/// Index of a canonical positional field name: "0", "1", ... without leading
/// zeros.
///
/// Tuple structs and tuple values share this naming scheme in HIR (the field
/// name of position n is the decimal index), so the name alone identifies the
/// position.
pub fn positional_field_index(name: &str) -> Option<usize> {
    if name.is_empty() || !name.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    if name.len() > 1 && name.starts_with('0') {
        return None;
    }
    name.parse::<usize>().ok()
}

/// C name of the payload aggregate of an enum variant inside the enum union.
pub fn variant_member(name: &str) -> String {
    format!("v_{}", crate::codegen::util::sanitize_ident(name))
}

/// C name of the n-th positional payload field of a variant or tuple.
pub fn positional_field(index: usize) -> String {
    format!("f{}", index)
}

/// Filler field emitted for otherwise empty structs (C has no empty structs).
pub const EMPTY_STRUCT_FIELD: &str = "_empty";

/// Layout names shared with the runtime header.
pub const TAG_FIELD: &str = "tag";
pub const UNION_FIELD: &str = "u";
pub const OPTION_SOME_MEMBER: &str = "some";
pub const RESULT_OK_MEMBER: &str = "ok";
pub const RESULT_ERR_MEMBER: &str = "err";

/// Function value fields.
pub const FN_ENV_FIELD: &str = "env";
pub const FN_PTR_FIELD: &str = "fn_ptr";

/// Fields of the generated trait object fat value.
pub const DYN_DATA_FIELD: &str = "data";
pub const DYN_VTABLE_FIELD: &str = "vtable";

/// Fields of the generated vtable struct, in slot order.
pub const VTABLE_DROP_FIELD: &str = "drop";
pub const VTABLE_CLONE_FIELD: &str = "clone";
pub const VTABLE_TRACE_FIELD: &str = "trace";
pub const VTABLE_DEBUG_FIELD: &str = "debug";

/// C name of the static table holding one concrete vtable.
pub fn vtable_table_name(vtable_id: usize) -> String {
    format!("lsaca_vtable_{}", vtable_id)
}

/// C name of one thunk of a concrete vtable.
///
/// The slot is "drop", "clone", "trace", "debug" or "m<index>" for the method
/// at that index in the trait object method list.
pub fn vtable_thunk_name(vtable_id: usize, slot: &str) -> String {
    format!("lsaca_vtable_{}_{}", vtable_id, slot)
}

/// C name of the vtable struct member that calls method slot `index`.
pub fn vtable_method_field(index: usize) -> String {
    format!("m{}", index)
}

impl TypeNames {
    /// A valid zero value of the given type, as a C expression. Used for
    /// pre-declared locals and block result temporaries; every managed value
    /// produced here owns its resources and must be released normally.
    pub fn zero_expr(&self, program: &hir::Program, ty: &Ty) -> String {
        match ty {
            Ty::Unit => String::from("((LsUnit){0})"),
            Ty::Bool => String::from("false"),
            Ty::Int(int_ty) => crate::codegen::util::int_literal(0, *int_ty),
            Ty::Float(float_ty) => crate::codegen::util::float_literal(0.0, *float_ty),
            Ty::Char => String::from("((uint32_t)0)"),
            Ty::String => String::from("ls_str_new()"),
            Ty::Vec(_) => format!("(({}){{0, 0, NULL}})", self.ctype(ty)),
            Ty::Rc(_) | Ty::Box(_) | Ty::HashMap(_, _) => {
                format!("(({})NULL)", self.ctype(ty))
            }
            Ty::Ref { inner, .. } if inner.is_unsized() => {
                format!("(({}){{0}})", self.ctype(ty))
            }
            Ty::Ref { .. } => format!("(({})NULL)", self.ctype(ty)),
            Ty::Option(elem) => {
                if **elem == Ty::String {
                    String::from("ls_opt_string_none()")
                } else {
                    format!("(({}){{0}})", self.ctype(ty))
                }
            }
            Ty::Result(ok, err) => {
                if **ok == Ty::String && **err == Ty::String {
                    String::from("ls_res_string_ok(ls_str_new())")
                } else {
                    format!(
                        "(({}){{ .tag = 0, .u = {{ .ok = {} }} }})",
                        self.ctype(ty),
                        self.zero_expr(program, ok)
                    )
                }
            }
            Ty::Tuple(elems) => {
                if elems.is_empty() {
                    return format!("(({}){{}})", self.ctype(ty));
                }
                let fields: Vec<String> = elems
                    .iter()
                    .enumerate()
                    .map(|(index, elem)| {
                        format!(
                            ".{} = {}",
                            positional_field(index),
                            self.zero_expr(program, elem)
                        )
                    })
                    .collect();
                format!("(({}){{ {} }})", self.ctype(ty), fields.join(", "))
            }
            Ty::Fn(_, _) => format!(
                "(({}){{ .{} = NULL, .{} = NULL }})",
                self.ctype(ty),
                FN_ENV_FIELD,
                FN_PTR_FIELD
            ),
            Ty::Struct(index) => {
                let fields = match program.structs.get(*index) {
                    Some(item) => &item.fields,
                    None => return format!("(({}){{0}})", self.ctype(ty)),
                };
                if fields.is_empty() {
                    return format!("(({}){{ .{} = 0 }})", self.ctype(ty), EMPTY_STRUCT_FIELD);
                }
                let inits: Vec<String> = fields
                    .iter()
                    .map(|field| {
                        format!(
                            ".{} = {}",
                            field_cname(&field.name),
                            self.zero_expr(program, &field.ty)
                        )
                    })
                    .collect();
                format!("(({}){{ {} }})", self.ctype(ty), inits.join(", "))
            }
            Ty::Enum(index) => {
                let item = match program.enums.get(*index) {
                    Some(item) => item,
                    None => return format!("(({}){{0}})", self.ctype(ty)),
                };
                let variant = match item.variants.first() {
                    Some(variant) => variant,
                    None => return format!("(({}){{0}})", self.ctype(ty)),
                };
                let tag = variant.tag as i64;
                if variant.fields.is_empty() {
                    format!("(({}){{ .tag = ((int32_t){}) }})", self.ctype(ty), tag)
                } else {
                    let fields: Vec<String> = variant
                        .fields
                        .iter()
                        .enumerate()
                        .map(|(field_index, field_ty)| {
                            format!(
                                ".{} = {}",
                                positional_field(field_index),
                                self.zero_expr(program, field_ty)
                            )
                        })
                        .collect();
                    format!(
                        "(({}){{ .tag = ((int32_t){}), .u = {{ .{} = {{ {} }} }} }})",
                        self.ctype(ty),
                        tag,
                        variant_member(&variant.name),
                        fields.join(", ")
                    )
                }
            }
            // The element storage is zero-initialised. Every zeroed element
            // representation is safe to release (managed kinds are NULL
            // pointers, discriminants are zero and vectors are empty), and an
            // array value is always overwritten before an element is read.
            Ty::Array(..) => format!("(({}){{0}})", self.ctype(ty)),
            Ty::Ptr { .. } => format!("(({})NULL)", self.ctype(ty)),
            // Storage is uninitialised by definition; zero is a safe bit
            // pattern and is never read before a write.
            Ty::MaybeUninit(_) => format!("(({}){{0}})", self.ctype(ty)),
            // Every member of a zeroed union is zero, which is the zero value
            // for the scalar and pointer field types permitted in unions.
            Ty::Union(_) => format!("(({}){{0}})", self.ctype(ty)),
            Ty::Slice(_) | Ty::Str | Ty::Dyn(_) => crate::codegen::util::internal_error(
                "cannot materialise an unsized value; slices, str and trait objects are only stored behind references",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TypeNames;
    use crate::types::{FloatTy, IntTy, Ty};

    #[test]
    fn mangles_types() {
        let mut names = TypeNames::default();
        names.structs.push(String::from("Point"));
        assert_eq!(names.mangle(&Ty::i64()), "i64");
        assert_eq!(names.mangle(&Ty::string()), "String");
        assert_eq!(names.mangle(&Ty::vec(Ty::i64())), "Vec_i64");
        assert_eq!(names.mangle(&Ty::option(Ty::string())), "Opt_String");
        assert_eq!(
            names.mangle(&Ty::result(Ty::i64(), Ty::string())),
            "Res_i64_String"
        );
        assert_eq!(names.mangle(&Ty::Struct(0)), "Point");
        assert_eq!(names.ctype(&Ty::Struct(0)), "LsPoint");
        assert_eq!(names.ctype(&Ty::string()), "LsString*");
        assert_eq!(names.ctype(&Ty::vec(Ty::string())), "LsVec_String");
        assert_eq!(names.ctype(&Ty::bool_()), "bool");
        assert_eq!(names.ctype(&Ty::Float(FloatTy::F32)), "float");
        assert_eq!(names.ctype(&Ty::Int(IntTy::U32)), "uint32_t");
        assert_eq!(names.mangle(&Ty::Int(IntTy::Isize)), "isize");
        assert_eq!(names.mangle(&Ty::Int(IntTy::Usize)), "usize");
        assert_eq!(names.ctype(&Ty::Int(IntTy::Isize)), "intptr_t");
        assert_eq!(names.ctype(&Ty::Int(IntTy::Usize)), "uintptr_t");
        assert_eq!(names.mangle(&Ty::slice(Ty::i64())), "Slice_i64");
        assert_eq!(names.ctype(&Ty::slice(Ty::i64())), "LsSlice_i64");
        assert_eq!(names.mangle(&Ty::str_()), "Str");
        assert_eq!(names.ctype(&Ty::str_()), "LsStr");
        assert_eq!(names.mangle(&Ty::dynamic(0)), "Dyn0");
        assert_eq!(names.ctype(&Ty::dynamic(0)), "LsDyn0");
        // References to unsized values are fat structs stored by value.
        assert_eq!(
            names.ctype(&Ty::Ref {
                mutable: false,
                inner: Box::new(Ty::str_())
            }),
            "LsStr"
        );
    }
}
