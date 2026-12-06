# 0007: References in user-defined storage and closures

* Status: accepted
* Target release: v2.7
* Author: maintainers, 2026-12-05

## Summary

v2.6 made a shared reference `&'a T` a legal payload of `Vec`, `Box`, arrays,
`Option` and `Result`. v2.7 completes the same rule for the language's own
aggregates and for closures: a tuple or user struct/enum may store references
transitively, `collect::<Vec<&T>>()` becomes legal, and a closure may capture a
shared reference (or a value containing one) by value. The borrow checker keeps
tracking the referent's loan through those aggregates; the ownership model, ORC
runtime, GC and code generation stay unchanged.

## Motivation

The v2.6 contract deliberately stopped at container payloads. That leaves the
natural expression of a borrowed view incomplete:

```ls
struct Row<'a> { value: &'a i64 }

fn main() {
    let number = 1;
    let row = Row { value: &number };
    let rows: Vec<Row> = vec![row];   // E0498 today
    println!("{}", rows.len());
}
```

The workaround is to store the reference separately, or to copy the integer,
which defeats the point of a zero-copy view. Tuples have the same problem:
`Vec<(&i64, i64)>` is rejected even though `Vec<&i64>` is accepted. Finally,
`.collect::<Vec<&String>>()` is rejected by a special case in the iterator
checker even when the iterator yields exactly those references, and a closure
that captures `&s` is rejected before the borrow checker can reason about it.

These are all the same missing rule: a reference may be stored in an aggregate
that is itself owned, as long as the aggregate's lifetime is tracked.

## Design

### Storage composition

A shared reference `&'a T` may be stored, directly or transitively, in:

* the supported v2.6 containers `Vec`, `Box`, `[T; N]`, `Option`, `Result`;
* tuples, including nested tuples;
* user-defined structs, tuple structs and enums, at any field depth.

The rule is structural: if a type's fields are all storable under this rule, the
type is storable. A consumer position applies the rule again, so
`Vec<Row<'a>>`, `Option<Box<Row<'a>>>`, `Vec<(&'a String, i64)>` and
`struct Table<'a> { rows: Vec<Row<'a>> }` are all accepted. A direct reference
field keeps its v2.2 rule: the pointee must not itself contain references;
`&'a Row<'a>` is accepted because the reference points at an owned aggregate.

Still rejected by `E0498`:

* `HashMap` keys or values that contain references (the map may rehash and move
  slots; see RFC 0002);
* `Rc` payloads that contain references (the payload may outlive the referent
  and the ORC cycle collector must not trace references);
* mutable references as elements (`Vec<&mut T>`, `Option<&mut T>` fields);
* `'static` storage.

A user type that contains a rejected position is rejected at its declaration,
and an aggregate that contains such a type is rejected when it is used. The
validator walks nominal fields with a visited-set so a recursive type such as
`struct Node { next: Option<Box<Node>> }` terminates.

### Lifetime use in type arguments

v2.6's field-lifetime checker did not count a lifetime that appeared only as a
type argument. Consequently `struct Table<'a> { rows: Vec<Row<'a>> }` reported
`E0392` ("lifetime parameter `'a` is never used") even though the lifetime was
used. v2.7 marks every lifetime argument encountered while checking a field as
used, and applies the existing rules to it: an undeclared lifetime is `E0261`,
`'static` in storage is `E0498`, and a missing lifetime in a direct reference
field is `E0106`. Lifetimes remain erased after type checking: no variance, no
outlives relations, no equality between named lifetimes.

### Loan transfer

The v2.6 aggregate-loan model already carries loans through `Vec`, `Option`,
`Result`, `Box` and function returns. v2.7 extends the same representation to
tuples, user aggregates and closures:

* constructing a `Row { value: &x }`, a tuple `(&x, 1)`, or a `Vec<Row>`
  adopts the loan on `x`;
* moving the aggregate transfers the loan to the new owner;
* moving or dropping `x` while a live aggregate still holds a reference is
  `E0505`;
* the loan ends at the aggregate's last use, so NLL-style reuse after the last
  use keeps working;
* copying a reference out of an aggregate registers a fresh loan, as it does for
  a container element today.

Granularity stays whole-aggregate, matching the existing `Vec` rule: borrowing
one field of a `Row` keeps the whole `Row` borrowed.

### collect

The iterator checker currently rejects every `collect` whose element type
contains a reference. v2.7 removes that special case. `iter.collect::<Vec<&T>>()`
instantiates the existing `__lsaca_it_collect_vec`; the call is an aggregate
return, so the loan carried by the iterator is transferred to the collected
vector. Moving the source while the collected vector is live is `E0505`; the
loan ends at the vector's last use. Collecting into a vector of owned values
remains the default and is unaffected.

### Closures

A closure captures by value (there are no `Fn`/`FnMut` traits and no by-reference
capture in 2.x). v2.7 allows a capture whose type contains only shared
references; the closure value owns a loan on every referent, exactly as a
container does. The loan ends at the closure's last use, and moving or dropping
the referent while the closure is live is `E0505`. A capture containing a
mutable reference stays `E0498` ("mutable references cannot be captured by
closures"). The closure environment is generated as an ordinary C struct holding
pointers; it never retains, releases, traces or drops a referent.

### Diagnostics

No new diagnostic code is introduced. `E0498` keeps its number and is narrowed
to `HashMap` elements, `Rc` payloads, mutable-reference elements, mutable
captures, `'static` storage and any other unsupported position. The message
names the allowed containers and aggregates. `E0392` stops firing for lifetimes
used only as type arguments. The error index therefore keeps its count.

## Drawbacks

* The storage validator now recurses through nominal types. The cycle guard and
  depth limit keep checking bounded, but very deep aggregate types cost more to
  check than the v2.6 container-only walk.
* Whole-aggregate loan granularity is conservative: mutating one field can
  conflict with a borrow of another field of the same `Row`.
* Closures remain by-value only, so a closure that needs to observe later
  mutations still needs `Rc`.
* Documentation has to distinguish "user aggregate" storage from the still
  rejected `HashMap`/`Rc` positions in every page that mentions E0498.

## Alternatives

1. **Do `HashMap` elements first.** Rejected for v2.7: the Swiss table moves
   every slot on growth, so a borrowed element cannot survive an insertion. That
   needs the Entry/rehash design from RFC 0002, not just a validator change.
2. **Keep user aggregates rejected and only add closures.** Rejected: the
   reference-carrying struct is the most common zero-copy view, and the `E0392`
   false positive makes it impossible to express the type at all.
3. **Introduce a general lifetime/borrow model now.** Rejected: variance,
   outlives and named equality are a larger change and are not needed for the
   storage composition above; they remain open beyond v2.8.
4. **Add a by-reference capture mode for closures.** Rejected: without `Fn`
   traits and closure lifetimes it would be a second, under-specified capture
   rule; by-value capture plus the existing loan model is the smaller step.

## Compatibility and migration

The change is additive: programs that compiled in 2.6 keep compiling. Some
programs that were rejected with `E0498` now compile; no acceptance is removed
except the deliberate mutable-capture and `HashMap`/`Rc` positions, which were
already rejected. No deprecation window is required. The release is 2.7.0.

## Unresolved questions

* `HashMap` elements and borrowed `Entry` (RFC 0002) - deferred.
* References inside `Rc` payloads and shared ownership of borrowed views -
  deferred; the ORC collector's traceable set must not include references.
* Mutable-reference elements and mutable closure captures - deferred.
* Variance, outlives relations and named-lifetime equality - deferred beyond v2.8.
* Self-referential structures - see
  [adr/0001-self-referential-structures.md](../adr/0001-self-referential-structures.md);
  not implemented in v2.7.
* Whether a future release needs partial-aggregate loan granularity for fields.
