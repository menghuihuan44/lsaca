//! Reference typing for v1.3: borrowing, dereferencing, the storage
//! restrictions from the design contract and the implicit reference
//! coercions.
//!
//! This module owns the coercions and the validation rules below; the
//! expression checker calls into it from the construction sites it guards.

use super::check::Checker;
use super::itype::{ITy, VarKind};
use super::tree::{TExpr, TExprKind, TLit};
use crate::ast;
use crate::diag::Diagnostic;
use crate::span::Span;

/// Where a reference value ultimately borrows from (v1.3 elision, design R6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provenance {
    /// The reference borrows from this function parameter.
    Param(usize),
    /// The reference borrows from a local value of the current function.
    Local,
    /// The reference comes from somewhere the analysis does not track.
    Unknown,
}

/// Combine the provenance of several alternative branches.
fn common_provenance(mut provenances: Vec<Provenance>) -> Provenance {
    match provenances.pop() {
        None => Provenance::Unknown,
        Some(first) => {
            if provenances.iter().all(|other| *other == first) {
                first
            } else {
                Provenance::Unknown
            }
        }
    }
}

/// Resolve a type and remove every outer reference level.
fn peel_references(checker: &Checker<'_>, ty: &ITy) -> ITy {
    let mut current = checker.infer.resolve(ty);
    let mut guard = 0;
    loop {
        guard += 1;
        if guard > 16 {
            return current;
        }
        match current {
            ITy::Ref { inner, .. } => current = checker.infer.resolve(&inner),
            _ => return current,
        }
    }
}

impl<'a> Checker<'a> {
    /// Resolve a type and remove every outer reference level.
    pub fn peel_refs(&self, ty: &ITy) -> ITy {
        peel_references(self, ty)
    }

    /// Peel references for pattern matching together with the match ergonomics
    /// binding mode: None means a by-value binding, Some(false) a shared
    /// reference and Some(true) a mutable reference.
    pub fn peel_pattern_refs(&self, ty: &ITy) -> (ITy, Option<bool>) {
        let mut current = self.infer.resolve(ty);
        let mut mode: Option<bool> = None;
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > 16 {
                return (current, mode);
            }
            match current {
                ITy::Ref { mutable, inner } => {
                    mode = Some(match mode {
                        None => mutable,
                        Some(true) => mutable,
                        Some(false) => false,
                    });
                    current = self.infer.resolve(&inner);
                }
                _ => return (current, mode),
            }
        }
    }

    /// Peel the references and cell types that field, index and method access
    /// implicitly dereference (shared references, Rc and Box payloads).
    pub fn peel_access_refs(&self, ty: &ITy) -> ITy {
        let mut current = self.infer.resolve(ty);
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > 16 {
                return current;
            }
            match current {
                ITy::Ref { inner, .. } => current = self.infer.resolve(&inner),
                ITy::Rc(inner) => current = self.infer.resolve(&inner),
                ITy::Box(inner) => current = self.infer.resolve(&inner),
                _ => return current,
            }
        }
    }

    /// How mutable the data behind a reference chain is. Some(true) means every
    /// level is mutable, Some(false) means at least one level is shared, and
    /// None means the type is not a reference at all.
    pub fn ref_chain_mutability(&self, ty: &ITy) -> Option<bool> {
        let mut current = self.infer.resolve(ty);
        let mut mutable = true;
        let mut seen = false;
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > 16 {
                break;
            }
            match current {
                ITy::Ref {
                    mutable: level,
                    inner,
                } => {
                    seen = true;
                    if !level {
                        mutable = false;
                    }
                    current = self.infer.resolve(&inner);
                }
                _ => break,
            }
        }
        if seen { Some(mutable) } else { None }
    }

    /// Whether a type stores a reference anywhere outside of a function
    /// signature. Used to reject references in aggregates: a struct or enum
    /// that has a borrowing field counts as borrowing too, so containers of
    /// borrowing values and closures capturing them stay rejected.
    ///
    /// Recursive types are ordinary in this language (a tree node holding
    /// Option<Box<Node>> fields), so the walk keeps the nominal types on the
    /// current path: revisiting one cannot discover a reference that the first
    /// visit did not already see. Without that guard a two-field recursive node
    /// makes the walk exponential in the depth limit, which used to cost
    /// minutes of type checking for a 30-line program.
    pub fn type_contains_ref(&mut self, ty: &ITy) -> bool {
        let mut path = Vec::new();
        self.type_contains_ref_at(ty, 0, &mut path)
    }

    fn type_contains_ref_at(
        &mut self,
        ty: &ITy,
        depth: usize,
        path: &mut Vec<(u8, usize)>,
    ) -> bool {
        if depth > 64 {
            return false;
        }
        match self.infer.resolve(ty) {
            ITy::Ref { .. } => true,
            ITy::Vec(inner) | ITy::Rc(inner) | ITy::Box(inner) | ITy::Option(inner) => {
                self.type_contains_ref_at(&inner, depth + 1, path)
            }
            ITy::Result(ok, err) => {
                self.type_contains_ref_at(&ok, depth + 1, path)
                    || self.type_contains_ref_at(&err, depth + 1, path)
            }
            ITy::HashMap(key, value) => {
                self.type_contains_ref_at(&key, depth + 1, path)
                    || self.type_contains_ref_at(&value, depth + 1, path)
            }
            ITy::Tuple(elems) => elems
                .iter()
                .any(|elem| self.type_contains_ref_at(elem, depth + 1, path)),
            ITy::Struct(struct_id) => {
                let key = (0u8, struct_id);
                if path.contains(&key) {
                    return false;
                }
                path.push(key);
                self.ensure_struct_fields(struct_id);
                let fields = self.struct_fields(struct_id);
                let found = fields
                    .iter()
                    .any(|(_, _, field_ty)| self.type_contains_ref_at(field_ty, depth + 1, path));
                path.pop();
                found
            }
            ITy::Enum(enum_id) => {
                let key = (1u8, enum_id);
                if path.contains(&key) {
                    return false;
                }
                path.push(key);
                self.ensure_enum_variants(enum_id);
                let variant_count = self.variant_count(enum_id);
                let mut found = false;
                for variant in 0..variant_count {
                    let fields = self.variant_fields(enum_id, variant);
                    if fields
                        .iter()
                        .any(|field_ty| self.type_contains_ref_at(field_ty, depth + 1, path))
                    {
                        found = true;
                        break;
                    }
                }
                path.pop();
                found
            }
            _ => false,
        }
    }

    /// Whether this type is or deep-stores a mutable borrow. Closure captures
    /// allow shared references but keep rejecting mutable ones, because a
    /// captured `&mut` would move the exclusive loan into the closure
    /// environment without a second aliasing rule.
    pub fn type_contains_mut_ref(&mut self, ty: &ITy) -> bool {
        let mut path = Vec::new();
        self.type_contains_mut_ref_at(ty, 0, &mut path)
    }

    fn type_contains_mut_ref_at(
        &mut self,
        ty: &ITy,
        depth: usize,
        path: &mut Vec<(u8, usize)>,
    ) -> bool {
        if depth > 64 {
            return false;
        }
        match self.infer.resolve(ty) {
            ITy::Ref { mutable, .. } => mutable,
            ITy::Vec(inner)
            | ITy::Rc(inner)
            | ITy::Box(inner)
            | ITy::Option(inner)
            | ITy::Slice(inner) => self.type_contains_mut_ref_at(&inner, depth + 1, path),
            ITy::Result(ok, err) => {
                self.type_contains_mut_ref_at(&ok, depth + 1, path)
                    || self.type_contains_mut_ref_at(&err, depth + 1, path)
            }
            ITy::HashMap(key, value) => {
                self.type_contains_mut_ref_at(&key, depth + 1, path)
                    || self.type_contains_mut_ref_at(&value, depth + 1, path)
            }
            ITy::Tuple(elems) => elems
                .iter()
                .any(|elem| self.type_contains_mut_ref_at(elem, depth + 1, path)),
            ITy::Struct(struct_id) => {
                let key = (0u8, struct_id);
                if path.contains(&key) {
                    return false;
                }
                path.push(key);
                self.ensure_struct_fields(struct_id);
                let fields = self.struct_fields(struct_id);
                let found = fields.iter().any(|(_, _, field_ty)| {
                    self.type_contains_mut_ref_at(field_ty, depth + 1, path)
                });
                path.pop();
                found
            }
            ITy::Enum(enum_id) => {
                let key = (1u8, enum_id);
                if path.contains(&key) {
                    return false;
                }
                path.push(key);
                self.ensure_enum_variants(enum_id);
                let variant_count = self.variant_count(enum_id);
                let mut found = false;
                for variant in 0..variant_count {
                    let fields = self.variant_fields(enum_id, variant);
                    if fields
                        .iter()
                        .any(|field_ty| self.type_contains_mut_ref_at(field_ty, depth + 1, path))
                    {
                        found = true;
                        break;
                    }
                }
                path.pop();
                found
            }
            _ => false,
        }
    }

    /// Whether this type is or deep-stores a borrow. Unlike
    /// [`Self::type_contains_ref`] the top-level fat pointer types `str`,
    /// `[T]` and `dyn Trait` are values of their own (they are only borrowed
    /// through a reference), so they do not count as borrows here. This is the
    /// predicate used when the elided lifetime of a return type is computed.
    pub fn type_borrows(&mut self, ty: &ITy) -> bool {
        match self.infer.resolve(ty) {
            ITy::Slice(_) | ITy::Str | ITy::Dyn(_) => false,
            _ => self.type_contains_ref(ty),
        }
    }

    /// Wrap an expression in explicit Deref nodes until its type is no longer a
    /// reference. Codegen uses those place expressions for builtin receivers.
    pub fn wrap_derefs(&self, mut expr: TExpr) -> TExpr {
        let mut guard = 0;
        while let ITy::Ref { inner, .. } = self.infer.resolve(&expr.ty) {
            guard += 1;
            if guard > 16 {
                break;
            }
            let ty = self.infer.resolve(&inner);
            let span = expr.span;
            expr = TExpr::new(
                ty,
                TExprKind::Deref {
                    expr: Box::new(expr),
                },
                span,
            );
        }
        expr
    }

    /// Whether a value of this type is a plain value type (no heap ownership,
    /// no references, no function values). Version 1.4 additionally allows
    /// mutable references to owned heap types; see
    /// [Self::is_mutable_reference_target] for the full answer.
    pub fn is_plain_value_type(&mut self, ty: &ITy) -> bool {
        self.is_plain_value_type_at(ty, 0)
    }

    fn is_plain_value_type_at(&mut self, ty: &ITy, depth: usize) -> bool {
        if depth > 64 {
            return false;
        }
        let resolved = self.infer.resolve(ty);
        match resolved {
            ITy::Unit | ITy::Bool | ITy::Char | ITy::Int(_) | ITy::Float(_) | ITy::Var(_) => true,
            ITy::Option(inner) => self.is_plain_value_type_at(&inner, depth + 1),
            ITy::Tuple(elems) => elems
                .iter()
                .all(|elem| self.is_plain_value_type_at(elem, depth + 1)),
            ITy::Result(ok, err) => {
                self.is_plain_value_type_at(&ok, depth + 1)
                    && self.is_plain_value_type_at(&err, depth + 1)
            }
            ITy::Ptr { .. } | ITy::Union(_) => true,
            ITy::MaybeUninit(inner) => self.is_plain_value_type_at(&inner, depth + 1),
            ITy::Struct(struct_id) => {
                self.ensure_struct_fields(struct_id);
                let fields = self.struct_fields(struct_id);
                fields
                    .iter()
                    .all(|(_, _, field_ty)| self.is_plain_value_type_at(field_ty, depth + 1))
            }
            ITy::Enum(enum_id) => {
                self.ensure_enum_variants(enum_id);
                let variant_count = self.variant_count(enum_id);
                let mut plain = true;
                for variant in 0..variant_count {
                    let fields = self.variant_fields(enum_id, variant);
                    for field_ty in &fields {
                        if !self.is_plain_value_type_at(field_ty, depth + 1) {
                            plain = false;
                        }
                    }
                }
                plain
            }
            _ => false,
        }
    }

    /// Reject a type that stores references (struct fields, enum payloads,
    /// collection elements, tuple elements, constructor payloads and closure
    /// captures). This is the single central guard for owned-storage
    /// positions: every payload that is inferred (rather than annotated) must
    /// be validated *after* unification, so callers run this on the resolved
    /// type. The type is resolved here as well so diagnostics never describe
    /// an unresolved variable as `_`.
    /// The diagnostic message for an unsized type used where a sized value is
    /// required: slices, str and trait objects may only appear behind a pointer.
    pub(crate) fn unsized_type_message(resolved: &ITy) -> String {
        match resolved {
            ITy::Dyn(_) => {
                "trait objects are unsized; use Box<dyn Trait>, Rc<dyn Trait> or &dyn Trait"
                    .to_string()
            }
            ITy::Str => "str is unsized; use a reference such as &str".to_string(),
            _ => "slices are unsized; use a reference such as &[T]".to_string(),
        }
    }

    pub fn validate_storage_type(&mut self, ty: &ITy, span: Span) -> bool {
        let resolved = self.infer.resolve(ty);
        // Unsized values cannot be stored in aggregates: they only exist behind
        // a pointer.
        if resolved.is_unsized() {
            let message = Self::unsized_type_message(&resolved);
            self.error_code(message, span, "E0001");
            return false;
        }
        if self.allow_ref_storage {
            // Compiler-owned iterator machinery stores references in adapter
            // fields and buffers. The types stay hidden in the prelude and the
            // borrow checker follows the source loan through the iterator
            // field, so this internal exemption does not weaken user code.
            return true;
        }
        let mut path = Vec::new();
        self.validate_storable_payload(&resolved, span, 0, &mut path)
    }
    /// Reject a type that stores a reference anywhere. This is the strict
    /// variant of [Self::validate_storage_type], for owned positions that are
    /// deliberately outside the v2.8 storage grammar: Rc payloads and any
    /// other position that cannot carry a loan. HashMap values moved into the
    /// storage grammar in v2.8, so they no longer use this variant.
    pub fn validate_strict_storage_type(&mut self, ty: &ITy, span: Span) -> bool {
        let resolved = self.infer.resolve(ty);
        if resolved.is_unsized() {
            let message = Self::unsized_type_message(&resolved);
            self.error_code(message, span, "E0001");
            return false;
        }
        if self.allow_ref_storage {
            return true;
        }
        if self.type_contains_ref(&resolved) {
            if std::env::var_os("LSACA_TRACE_STORAGE").is_some() {
                eprintln!(
                    "STORAGE-LEAK {:?}",
                    std::backtrace::Backtrace::force_capture()
                );
            }
            self.report_storage_ref(&resolved, span);
            return false;
        }
        true
    }

    /// The v2.8 storage grammar:
    ///
    /// ```text
    /// storage := &'a T
    ///          | Vec<storage>
    ///          | Box<storage>
    ///          | [storage; N]
    ///          | Option<storage>
    ///          | Result<storage, E>
    ///          | Result<T, storage>
    ///          | (storage, ...)
    ///          | struct/enum whose fields are storage
    ///          | HashMap<owned-key, storage>
    /// ```
    ///
    /// Nominal types are walked through their resolved fields, with a visited
    /// set so recursive types such as `Option<Box<Node>>` terminate. Mutable
    /// references are still not storage payloads.
    fn validate_storable_payload(
        &mut self,
        ty: &ITy,
        span: Span,
        depth: usize,
        path: &mut Vec<(u8, usize)>,
    ) -> bool {
        if depth > 64 {
            return true;
        }
        let resolved = self.infer.resolve(ty);
        match &resolved {
            ITy::Ref { mutable: false, .. } => true,
            ITy::Ref { mutable: true, .. } => {
                let described = self.describe_resolved(&resolved);
                self.error_code(
                    format!(
                        "mutable references cannot be stored in this type (found {}); v2.8 only allows shared references in Vec, Box, arrays, Option, Result, tuples, user-defined structs and enums, and HashMap values",
                        described
                    ),
                    span,
                    "E0498",
                );
                false
            }
            ITy::Vec(inner) | ITy::Box(inner) | ITy::Array(inner, _) => {
                self.validate_storable_payload(inner, span, depth + 1, path)
            }
            ITy::Option(inner) => self.validate_storable_payload(inner, span, depth + 1, path),
            ITy::Result(ok, err) => {
                self.validate_storable_payload(ok, span, depth + 1, path)
                    && self.validate_storable_payload(err, span, depth + 1, path)
            }
            ITy::Tuple(elems) => {
                let mut valid = true;
                for elem in elems {
                    if !self.validate_storable_payload(elem, span, depth + 1, path) {
                        valid = false;
                    }
                }
                valid
            }
            // HashMap values joined the storage grammar in v2.8. Keys are
            // validated separately by validate_hash_map_key_type, so only the
            // value position needs the storage walk here.
            ITy::HashMap(_, value) => self.validate_storable_payload(value, span, depth + 1, path),
            ITy::Struct(id) => {
                let key = (0u8, *id);
                if path.contains(&key) {
                    return true;
                }
                path.push(key);
                self.ensure_struct_fields(*id);
                let fields = self.struct_fields(*id);
                let mut valid = true;
                for (_, _, field_ty) in fields {
                    if !self.validate_storable_payload(&field_ty, span, depth + 1, path) {
                        valid = false;
                    }
                }
                path.pop();
                valid
            }
            ITy::Enum(id) => {
                let key = (1u8, *id);
                if path.contains(&key) {
                    return true;
                }
                path.push(key);
                self.ensure_enum_variants(*id);
                let variant_count = self.variant_count(*id);
                let mut valid = true;
                for variant in 0..variant_count {
                    let fields = self.variant_fields(*id, variant);
                    for field_ty in fields {
                        if !self.validate_storable_payload(&field_ty, span, depth + 1, path) {
                            valid = false;
                        }
                    }
                }
                path.pop();
                valid
            }
            _ => {
                // HashMap, Rc and any other position outside the v2.7 grammar:
                // a type that does not carry a reference is still storable, so
                // only borrowing values are rejected.
                if self.type_contains_ref(&resolved) {
                    self.report_storage_ref(&resolved, span);
                    false
                } else {
                    true
                }
            }
        }
    }

    fn report_storage_ref(&mut self, ty: &ITy, span: Span) {
        let described = self.describe_resolved(ty);
        self.error_code(
            format!(
                "references cannot be stored in this type (found {}); v2.8 allows them in Vec, Box, arrays, Option, Result, tuples, user-defined structs and enums, and HashMap values",
                described
            ),
            span,
            "E0498",
        );
    }

    /// Validate a struct or enum field. A field may hold exactly one reference,
    /// shared or mutable, whose pointee is itself borrow-free. A struct with a
    /// mutable reference field is never Copy (see `Program::classify_types`
    /// and `is_copy_ty_inner`), so the field cannot be duplicated into two
    /// aliasing mutable references. Collections of borrowing values remain
    /// rejected (they would weaken the lifetime-erasing storage invariant).
    pub fn validate_field_type(&mut self, ty: &ITy, span: Span) -> bool {
        let resolved = self.infer.resolve(ty);
        match &resolved {
            ITy::Ref {
                mutable: false,
                inner,
            } => {
                // v2.6: compiler-owned iterator machinery may borrow a
                // container whose elements are themselves references, so
                // iterating a Vec<&T> by reference keeps working. User structs
                // still follow the direct-reference-field rule.
                if self.allow_ref_storage {
                    return true;
                }
                if self.type_contains_ref(&inner.clone()) {
                    let described = self.describe_resolved(&resolved);
                    self.error_code(
                        format!(
                            "a reference field cannot point at a value that itself borrows (found {})",
                            described
                        ),
                        span,
                        "E0498",
                    );
                    return false;
                }
                true
            }
            ITy::Ref {
                mutable: true,
                inner,
            } => {
                // v2.3: a mutable reference field is allowed when its pointee
                // is borrow-free. Such a struct is never Copy (see
                // Program::classify_types and is_copy_ty_inner), so the field
                // cannot be duplicated into two aliasing mutable references.
                // v2.6: the prelude iterator machinery is exempt so &mut Vec<&T>
                // can be walked element by element.
                if self.allow_ref_storage {
                    return true;
                }
                if self.type_contains_ref(&inner.clone()) {
                    let described = self.describe_resolved(&resolved);
                    self.error_code(
                        format!(
                            "a reference field cannot point at a value that itself borrows (found {})",
                            described
                        ),
                        span,
                        "E0498",
                    );
                    return false;
                }
                true
            }
            _ => self.validate_storage_type(&resolved, span),
        }
    }

    /// Validate a type that is allowed to be a reference: references may only
    /// appear as function parameter types, return types, local let types and
    /// expression result types. Mutable references must be plain values.
    pub fn validate_value_type(&mut self, ty: &ITy, span: Span) -> bool {
        let resolved = self.infer.resolve(ty);
        if resolved.is_unsized() {
            let message = Self::unsized_type_message(&resolved);
            self.error_code(message, span, "E0001");
            return false;
        }
        match resolved {
            ITy::Ref { mutable, inner } => {
                let mut valid = true;
                if mutable
                    && !self.infer.resolve(&inner).is_unsized()
                    && !self.is_mutable_reference_target(&inner)
                {
                    let described = self.describe_resolved(&inner);
                    self.error_code(
                        format!(
                            "mutable references to {} are not supported; take &{} or restructure the code",
                            described, described
                        ),
                        span,
                        "E0498",
                    );
                    valid = false;
                }
                // An unsized pointee (slice, str or trait object) is exactly
                // the supported way to use those types, so it needs no further
                // validation here.
                if !self.infer.resolve(&inner).is_unsized()
                    && !self.validate_value_type(&inner, span)
                {
                    valid = false;
                }
                valid
            }
            ITy::Fn(params, ret) => {
                let mut valid = true;
                for param in params.iter() {
                    if !self.validate_value_type(param, span) {
                        valid = false;
                    }
                }
                if !self.validate_value_type(&ret, span) {
                    valid = false;
                }
                valid
            }
            ITy::Vec(inner) => self.validate_storage_type(&inner, span),
            // Arrays are storage positions too: v2.6 allows [&T; N] and the
            // forbidden mutable-reference elements get the storage diagnostic.
            ITy::Array(inner, _) => self.validate_storage_type(&inner, span),
            // Option and Result payloads are value positions: a borrowing
            // payload such as Option<Token<'a>> is legal in parameters and
            // return types.
            ITy::Option(inner) => self.validate_value_type(&inner, span),
            ITy::Box(inner) => {
                // Box may point at an unsized value, such as Box<dyn Trait>.
                if self.infer.resolve(&inner).is_unsized() {
                    true
                } else {
                    self.validate_storage_type(&inner, span)
                }
            }
            ITy::Rc(inner) => {
                // Rc payloads are outside the v2.6 storage grammar.
                if self.infer.resolve(&inner).is_unsized() {
                    true
                } else {
                    self.validate_strict_storage_type(&inner, span)
                }
            }
            ITy::Result(ok, err) => {
                self.validate_value_type(&ok, span) && self.validate_value_type(&err, span)
            }
            ITy::HashMap(key, value) => {
                // v2.8: keys stay owned key types; values joined the storage
                // grammar and are validated like every other container payload.
                self.validate_hash_map_key_type(&key, span);
                self.validate_storage_type(&value, span)
            }
            ITy::Tuple(elems) => {
                let mut valid = true;
                for elem in elems.iter() {
                    if !self.validate_value_type(elem, span) {
                        valid = false;
                    }
                }
                valid
            }
            _ => true,
        }
    }

    /// Coerce an expression to the expected type. Only reference coercions are
    /// implicit: &mut T to &T, and &Rc<T> / &Box<T> to &T.
    pub fn coerce_to(&mut self, expr: TExpr, expected: &ITy, span: Span) -> TExpr {
        let actual = self.infer.resolve(&expr.ty);
        let wanted = self.infer.resolve(expected);
        let mut probe = self.infer.clone();
        if probe.unify(&actual, &wanted).is_ok() {
            let _ = self.unify_quiet(&actual, &wanted);
            return expr;
        }
        // A string literal in a &str-expected context becomes a static string
        // slice: only the expression type changes, the lowerer emits a literal
        // that points at interned bytes instead of an owned String allocation.
        // This must come before the reference coercions because the literal is
        // an owned String value, not a reference, so no borrow is introduced.
        if let TExprKind::Lit(TLit::Str(_)) = &expr.kind
            && let ITy::Ref {
                mutable: false,
                inner,
            } = &wanted
            && matches!(self.infer.resolve(inner), ITy::Str)
        {
            return TExpr::new(wanted.clone(), expr.kind, span);
        }
        // Trait-object and slice/str coercions (DESIGN 2.0 sections 7 and 8) are
        // tried before the reference reborrow block: `&mut Vec<T>` to `&[T]`
        // must lower to a slice node, not to a plain reference reborrow.
        if let Some(coerced) = self.try_dyn_coerce(expr.clone(), &actual, &wanted, span) {
            return coerced;
        }
        if let Some(coerced) = self.try_slice_coerce(expr.clone(), &actual, &wanted, span) {
            return coerced;
        }
        if let (
            ITy::Ref {
                inner: actual_inner,
                ..
            },
            ITy::Ref {
                mutable: wanted_mutable,
                inner: wanted_inner,
            },
        ) = (&actual, &wanted)
        {
            let actual_inner = self.infer.resolve(actual_inner);
            let wanted_inner = self.infer.resolve(wanted_inner);
            if !*wanted_mutable {
                let mut probe = self.infer.clone();
                if probe.unify(&actual_inner, &wanted_inner).is_ok() {
                    let _ = self.unify_quiet(&actual_inner, &wanted_inner);
                    return TExpr::new(
                        wanted.clone(),
                        TExprKind::Ref {
                            mutable: false,
                            expr: Box::new(expr),
                        },
                        span,
                    );
                }
                let cell_payload = match &actual_inner {
                    ITy::Rc(inner) | ITy::Box(inner) => Some(self.infer.resolve(inner)),
                    _ => None,
                };
                if let Some(cell_payload) = cell_payload {
                    let mut probe = self.infer.clone();
                    if probe.unify(&cell_payload, &wanted_inner).is_ok() {
                        let _ = self.unify_quiet(&cell_payload, &wanted_inner);
                        return TExpr::new(
                            wanted.clone(),
                            TExprKind::Ref {
                                mutable: false,
                                expr: Box::new(expr),
                            },
                            span,
                        );
                    }
                }
            }
        }
        if !self.unify_quiet(&actual, &wanted) {
            self.report_mismatch(&wanted, &actual, span);
        }
        expr
    }

    /// Check a borrow expression: &place or &mut place.
    pub fn check_ref(
        &mut self,
        mutable: bool,
        inner: &ast::Expr,
        span: Span,
        hint: Option<&ITy>,
    ) -> TExpr {
        // `&base[start..end]` is a slice borrow rather than an ordinary borrow of
        // an unsized value: check it directly so no temporary-value diagnostic is
        // reported for the inner slice expression.
        if let ast::ExprKind::Slice {
            base,
            start,
            end,
            inclusive,
        } = &inner.kind
        {
            return self.check_slice_ref(
                mutable,
                base,
                start.as_deref(),
                end.as_deref(),
                *inclusive,
                span,
                hint,
            );
        }
        let pointee_hint = hint.and_then(|hint| match self.infer.resolve(hint) {
            ITy::Ref { inner, .. } => Some((*inner).clone()),
            _ => None,
        });
        let inner_expr = self.check_expr(inner, pointee_hint.as_ref());
        let inner_ty = self.infer.resolve(&inner_expr.ty);
        if inner_ty.is_never() {
            return self.never_expr(span);
        }
        // A temporary may be borrowed directly in a call argument, where the
        // borrow only lives until the end of the call; every other position
        // still requires a place (E0745).
        let is_temporary = !self.is_place_expr(&inner_expr);
        if is_temporary && self.temp_borrow_depth == 0 {
            self.error_code(
                "cannot borrow a temporary value, bind it to a local first".to_string(),
                span,
                "E0745",
            );
            return self.never_expr(span);
        }
        if mutable && !is_temporary {
            let _ = self.require_mutable_place(&inner_expr, span, "borrow this value as mutable");
        }
        if mutable && !inner_ty.is_unsized() && !self.is_mutable_reference_target(&inner_ty) {
            let described = self.describe_resolved(&inner_ty);
            self.error_code(
                format!(
                    "mutable references to {} are not supported; take &{} or restructure the code",
                    described, described
                ),
                span,
                "E0498",
            );
        }
        let ty = ITy::Ref {
            mutable,
            inner: Box::new(inner_ty),
        };
        self.apply_hint(&ty, hint);
        TExpr::new(
            ty,
            TExprKind::Ref {
                mutable,
                expr: Box::new(inner_expr),
            },
            span,
        )
    }

    /// Check a dereference expression: *reference.
    pub fn check_deref(&mut self, inner: &ast::Expr, span: Span, hint: Option<&ITy>) -> TExpr {
        let inner_expr = self.check_expr(inner, None);
        let inner_ty = self.infer.resolve(&inner_expr.ty);
        match inner_ty {
            ITy::Never => self.never_expr(span),
            ITy::Ref { inner, .. } => {
                let pointee = self.infer.resolve(&inner);
                self.apply_hint(&pointee, hint);
                TExpr::new(
                    pointee,
                    TExprKind::Deref {
                        expr: Box::new(inner_expr),
                    },
                    span,
                )
            }
            ITy::Ptr { mutable, inner } => {
                let pointer = ITy::Ptr {
                    mutable,
                    inner: inner.clone(),
                };
                let described = self.describe_resolved(&pointer);
                self.require_unsafe(span, format!("dereferencing {}", described));
                let pointee = self.infer.resolve(&inner);
                self.apply_hint(&pointee, hint);
                TExpr::new(
                    pointee,
                    TExprKind::Deref {
                        expr: Box::new(inner_expr),
                    },
                    span,
                )
            }
            ITy::Var(id) => {
                // A literal-only variable cannot be a reference: default the
                // literal and report the concrete type instead of the generic
                // annotations-needed error.
                let literal_default = match self.infer.var_kind(id) {
                    VarKind::IntLiteral => Some(ITy::i32()),
                    VarKind::FloatLiteral => Some(ITy::f64()),
                    VarKind::General => None,
                };
                if let Some(default) = literal_default {
                    let _ = self.unify_quiet(&ITy::Var(id), &default);
                    let described = self.describe_resolved(&default);
                    self.error_code(
                        format!("type {} cannot be dereferenced", described),
                        span,
                        "E0614",
                    );
                    return self.never_expr(span);
                }
                let pointee = match hint {
                    Some(hint) => self.infer.resolve(hint),
                    None => self.infer.fresh_var(),
                };
                let reference = ITy::Ref {
                    mutable: false,
                    inner: Box::new(pointee.clone()),
                };
                if self.unify_quiet(&ITy::Var(id), &reference) {
                    TExpr::new(
                        pointee,
                        TExprKind::Deref {
                            expr: Box::new(inner_expr),
                        },
                        span,
                    )
                } else {
                    self.error_code(
                        "type annotations needed: cannot dereference a value of unknown type"
                            .to_string(),
                        span,
                        "E0282",
                    );
                    self.never_expr(span)
                }
            }
            other => {
                let described = self.describe_resolved(&other);
                self.error_code(
                    format!("type {} cannot be dereferenced", described),
                    span,
                    "E0614",
                );
                self.never_expr(span)
            }
        }
    }

    /// Index of the parameter bound to this local C name, if any.
    pub fn param_index_for(&self, c_name: &str) -> Option<usize> {
        let info = self.fns.get(self.current_fn)?;
        info.param_cnames
            .iter()
            .position(|candidate| candidate == c_name)
    }

    /// Provenance of a place expression: where the place lives.
    pub fn place_provenance(&self, expr: &TExpr) -> Provenance {
        match &expr.kind {
            TExprKind::Local { c_name, .. } => match self.param_index_for(c_name) {
                Some(index) => Provenance::Param(index),
                None => Provenance::Local,
            },
            TExprKind::Capture { .. } => Provenance::Local,
            TExprKind::Field { base, .. } | TExprKind::Index { base, .. } => {
                self.place_provenance(base)
            }
            TExprKind::Deref { expr } => self.reference_source(expr),
            _ => Provenance::Unknown,
        }
    }

    /// Provenance of a reference-valued expression: which input it borrows.
    pub fn reference_source(&self, expr: &TExpr) -> Provenance {
        match &expr.kind {
            TExprKind::Ref { expr, .. } => {
                if self.is_place_expr(expr) {
                    self.place_provenance(expr)
                } else {
                    self.reference_source(expr)
                }
            }
            TExprKind::Local { c_name, .. } => match self.param_index_for(c_name) {
                Some(index) => Provenance::Param(index),
                None => self
                    .ref_local_sources
                    .get(c_name)
                    .copied()
                    .unwrap_or(Provenance::Unknown),
            },
            TExprKind::Capture { .. } => Provenance::Local,
            TExprKind::Deref { expr } => self.reference_source(expr),
            TExprKind::Field { base, .. } | TExprKind::Index { base, .. } => {
                self.reference_source(base)
            }
            TExprKind::Block(block) => match &block.tail {
                Some(tail) => self.reference_source(tail),
                None => Provenance::Unknown,
            },
            TExprKind::If {
                then_block,
                else_expr,
                ..
            } => {
                let mut provenances = Vec::new();
                if let Some(tail) = &then_block.tail {
                    provenances.push(self.reference_source(tail));
                }
                if let Some(else_expr) = else_expr {
                    provenances.push(self.reference_source(else_expr));
                }
                common_provenance(provenances)
            }
            TExprKind::Match { arms, .. } => common_provenance(
                arms.iter()
                    .map(|arm| self.reference_source(&arm.body))
                    .collect(),
            ),
            TExprKind::Cast { expr } | TExprKind::Unary { expr, .. } => self.reference_source(expr),
            _ => Provenance::Unknown,
        }
    }

    /// Check that a returned reference borrows from the elided lifetime source
    /// (design R6). Unknown provenance is left to the borrow checker.
    pub fn check_returned_reference(&mut self, value: &TExpr, source: Option<usize>, span: Span) {
        let value_ty = self.infer.resolve(&value.ty);
        let bare_ref = matches!(value_ty, ITy::Ref { .. });
        if !self.type_borrows(&value_ty) {
            return;
        }
        match self.reference_source(value) {
            Provenance::Param(actual) => {
                if let Some(expected) = source
                    && actual != expected
                {
                    let param_name = self
                        .fns
                        .get(self.current_fn)
                        .and_then(|info| info.decl.params.get(expected))
                        .map(|param| param.name.clone())
                        .unwrap_or_else(|| format!("p{}", expected));
                    let message = if bare_ref {
                        "returns a reference to a value that is not the elided lifetime source"
                            .to_string()
                    } else {
                        "returns a value that borrows from a parameter that is not the elided lifetime source"
                            .to_string()
                    };
                    let diag = Diagnostic::error(message, span)
                        .with_code("E0515")
                        .with_note(format!(
                            "the return type borrows from parameter '{}', but this value borrows from another input",
                            param_name
                        ));
                    self.diagnostics.push(diag);
                }
            }
            Provenance::Local => {
                let message = if bare_ref {
                    "returns a reference to a local value".to_string()
                } else {
                    "returns a value that borrows from a local variable".to_string()
                };
                let diag = Diagnostic::error(message, span)
                    .with_code("E0515")
                    .with_note(
                        "the returned value must borrow from a function parameter".to_string(),
                    );
                self.diagnostics.push(diag);
            }
            Provenance::Unknown => {}
        }
    }
}
