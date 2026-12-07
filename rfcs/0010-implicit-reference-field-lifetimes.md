# 0010: Implicit reference-field lifetimes

* Status: accepted
* Target release: v2.9
* Author: maintainers, 2026-12-07

## Summary

A user-defined type no longer has to declare a lifetime parameter, or name one
on every field, when it stores references. This is accepted:

```ls
struct View { data: &[i64], first: Option<&i64> }
```

The older annotated form remains accepted:

```ls
struct View<'a> { data: &'a [i64], first: Option<&'a i64> }
```

The compiler still erases lifetimes after type checking and still tracks the
borrow through the aggregate's loans. No region-inference engine, constraint
solver, variance rule, outlives relation or named-lifetime equality is added.
This is an ergonomics change to storage and type declarations, not a new borrow
model.

## Motivation

Reference-carrying view types are the natural way to keep a large value owned
while exposing a small borrowed window into it. Before this change, every such
type carried ceremony that added no checking power:

```ls
struct Row<'a> {
    value: &'a i64,
}

struct Table<'a> {
    rows: Vec<Row<'a>>,
}

fn first<'a>(table: &'a Table<'a>) -> &'a i64 {
    table.rows[0].value
}
```

The lifetime name is erased after type checking. It documents intent, but the
borrow checker does not use it to prove safety: it proves aliasing through the
loans attached to values. The annotation therefore leaked into type names,
`impl` headers, field declarations, parameter types and return types without
making any of those programs safer. The practical workaround was to copy data
or avoid view types, which made the owned/borrowed split harder to use than the
ownership model requires.

Removing the annotation also exposed a second issue: an aggregate returned from
a function that borrowed from more than one input used to track only one input
loan. With explicit type lifetimes carrying the documentation, the omission was
less visible; with implicit field lifetimes it would have become a soundness
hole. The implementation fixes multi-input aggregate returns at the same time
(see Design, loan transfer).

## Design

### Accepted surface

A struct, tuple struct or enum may contain a direct shared or mutable reference
field and omit the lifetime parameter on the type:

```ls
struct View { data: &[i64] }
struct Pair { left: &i64, right: &i64 }
struct Buffer { data: &mut [i64] }
enum Token { Word(&str), Number(i64) }
```

References nested through the storage grammar already accepted in v2.6-v2.8
also need no annotation: `Vec<T>`, `Box<T>`, fixed-size arrays, `Option<T>`,
`Result<T, E>`, tuples, user-defined structs/enums and `HashMap<K, V>` values.
A generic user type may omit the field lifetime in the same way:

```ls
struct Slice<T> { items: &[T] }
```

An `impl` block for a reference-carrying type needs no lifetime parameter:

```ls
impl View {
    fn len(&self) -> usize { self.data.len() }
}
```

The annotated forms continue to compile, including `struct View<'a> { data:
&'a [i64] }`, `impl<'a> View<'a>` and explicit function signatures such as
`fn choose<'a>(first: &'a i64, second: &'a i64) -> &'a i64`. Function parameter
and return elision is unchanged; this RFC only removes the requirement on
reference-carrying type declarations and their fields.

### Rejected spellings and diagnostics

No new diagnostic code is introduced; the error index stays at 94 codes.

| Written | Result |
| --- | --- |
| `struct View { data: &[i64] }` | accepted |
| `struct View<'a> { data: &'a [i64] }` | accepted; the older form |
| `struct View { data: &'_ [i64] }` | `E0106`; write `&[i64]` |
| `struct View { data: &'missing i64 }` | `E0261`; the lifetime is not declared |
| `struct View { data: &'static i64 }` | `E0498`; `'static` storage is not supported |
| `struct View<'a> { data: &[i64] }` | `E0392`; `'a` is declared but never used |

The E0392 row matters for migration: keeping the type parameter while dropping
its use from the fields is an error. Remove the parameter from both places, or
keep both annotations.

### Loan semantics

The change does not alter the loan model:

* Constructing a view adopts the loan of the referent. Moving or dropping the
  referent while the view is live is `E0505`.
* Reading a reference field, or copying a view, keeps the loan until the view's
  last use; the loan ends at that last use.
* Returning an aggregate that stores references carries the loans of every
  reference-carrying input, not just the first one. With
  `fn make(a: &String, b: &String) -> Pair`, the result keeps both `a` and
  `b` alive; moving either while the result is live is `E0505`.
* A function returning a plain reference (`-> &T`) keeps its existing rule
  and remains conservative. Explicit lifetime parameters may document which
  input the reference is intended to borrow from, but they do not introduce a
  named-lifetime equality or a region solver.
* References stored in a view are never retained, released, traced or dropped
  by the ORC runtime. They remain untraceable; `Rc` payloads stay strict.

The implementation tracks aggregate loans rather than adding lifetime
quantification. Variance, outlives relations and named-lifetime equality remain
out of scope for v2.9 and are not implied by this syntax.

## Drawbacks

* A type name such as `View` no longer tells the reader that the value holds
  a borrow. Documentation, editor support and field names must carry that
  information instead.
* The annotated form was explicit about lifetime relationships. Removing it
  makes some APIs visually shorter but less self-describing, especially when a
  type has several reference fields with different intended sources.
* Because there is still no named-lifetime equality, some complex APIs remain
  approximated by the conservative aggregate-loan rule. Users who need to
  document a relation can keep the older annotated form, but the compiler does
  not check a full relation.
* The change accepts a new spelling for a common declaration, so examples and
  style guidance need a consistent choice. The documentation uses the implicit
  form by default and shows the annotated form when it clarifies intent.
* There is no runtime or compile-time performance cost; the change removes
  checking work rather than adding it.

## Alternatives

1. **Keep required annotations.** This preserves the explicit type-level signal,
   but keeps the ceremony that motivated the change and forces every view type,
   `impl` header and nested type argument to repeat a name that the checker
   erases.
2. **Full region inference and a lifetime solver.** This would allow named
   relationships and more precise APIs, but it is a much larger type-system
   project, conflicts with the current erasure model and is not needed for the
   ergonomics problem being solved.
3. **Require `'_` on fields but not on the type.** This is more ceremony than
   omission and would conflict with the existing `E0106` rule that treats a
   field `'_` as a missing lifetime specifier.
4. **Declare the lifetime on the type but elide it on fields.** This leaves
   `E0392` and `E0261` traps and does not remove the type-level ceremony.
5. **Make all user types implicitly lifetime-polymorphic.** This is effectively
   full inference (option 2) without a specification, so it is out of scope.

Option 1 (omit the lifetime; keep the annotated form as an escape hatch) wins
because it is the smallest change, preserves explicit code for readers who want
it, and adds no runtime or compile-time cost.

## Compatibility and migration

The change is additive. Every program accepted by 2.8.0 continues to compile.
No keyword, diagnostic code, standard-library signature or runtime behavior
changes, and no deprecation warning is introduced. The release is 2.9.0.

Migration is mechanical:

```diff
-struct View<'a> { data: &'a [i64] }
+struct View { data: &[i64] }
```

Keeping the annotated form is also valid. Do not keep `'a` on the type while
removing it from every field: that is the `E0392` unused-lifetime error.
Fields written with `'_` must be changed to the bare reference form, and
`'static` fields remain unsupported.

## Implementation note

The change was implemented as a feasibility spike before this RFC was written,
to confirm that the existing type erasure and aggregate-loan machinery could
carry the semantics without a region solver. The implementation commit is
4c4890a. Until 2.9.0 ships, the change is described as planned for 2.9.0 rather
than as released behavior. The spike added:

* acceptance of omitted field and type lifetimes, with the diagnostics in the
  table above;
* loan tracking for implicit reference fields, including the multi-input
  aggregate-return fix, with acceptance/rejection tests in
  `crates/lsaca/tests/robustness.rs` and `crates/lsaca/src/borrow.rs`;
* existing runtime fixtures for reference-carrying views (the storage
  representation is unchanged), and acceptance/rejection cases in
  `scripts/check_limitations.py`;
* the language reference, limitations, deviations, tutorial, README, STATUS and
  CHANGELOG updates.

## Unresolved questions

* Variance, outlives relations, named-lifetime equality and generic lifetime
  bounds remain unspecified.
* Whether a future release accepts `'_` as an explicit elision marker, or
  keeps `E0106` for field `'_`, is open.
* `'static` storage and self-referential structures remain governed by
  `adr/0001-self-referential-structures.md`.
* Style guidance for when to keep an explicit annotation is documentation
  policy, not a language rule.
* The interaction with the planned v3.1 concurrency surface is out of scope;
  reference storage remains shared-access and non-atomic in 2.9.
