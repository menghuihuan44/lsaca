# 0001: Self-referential structures stay out of 2.x

* Status: accepted
* Target release: v2.6 (decision only; no implementation)
* Author: lsaca maintainers, 2026-12-05

## Context

A self-referential structure stores, inside one value, a reference to another
part of that same value: a parser holding a slice into its own input buffer, a
node pointing at a sibling field, or a `Vec` of views into a `String` that the
same struct owns. Rust supports this shape only through `Pin` plus unsafe code
(or through an arena / index indirection), because moving the struct would
leave the stored pointer dangling.

lsaca 2.x has three properties that make the naive shape impossible to accept:

1. Values move. Assignment, passing by value, returning, and growing a `Vec`
   move the bytes of a value. A reference into the moved value would point at
   the old location.
2. The borrow checker tracks loans against locals, parameters and captures. It
   has no notion of a loan whose target is a field of the value that owns the
   reference, and lifetimes are erased after type checking.
3. Safe lsaca has no way to promise that a value will never move again. The
   2.5 unsafe surface (raw pointers, `extern "C"`, `MaybeUninit`) is an FFI
   escape hatch; it does not change the safe ownership model.

## Decision

2.x does **not** support self-referential structures in safe code. A struct or
enum may store a reference to a value it does not own, including a reference
passed in by the caller, but it may not store a reference to one of its own
fields, and there is no `Pin`, `#[pin]`, `Unpin` or move-restricting attribute.

The existing, supported alternatives are:

* store an index or key (`usize`, a name, a slot id) and resolve it against the
  owning collection on each access;
* keep the data in an owner outside the view and pass `&Owner` / return a
  `Vec<&T>` of views (v2.6 makes this practical);
* use `Rc` and interior mutation for a shared graph, accepting that ORC cycle
  collection is what reclaims cycles;
* keep the pointer-shaped code at an FFI boundary under `unsafe`, where the
  programmer already owns the lifetime argument.

This is a deliberate restriction, not an oversight. It is listed in
[docs/language/limitations.md](../docs/language/limitations.md) and the v2.6
contract in [ROADMAP.md](../ROADMAP.md).

## Future option (not scheduled)

If lsaca later supports the shape, the least invasive design is a pin-like
heap wrapper rather than a new language keyword:

* `Pin<T>` owns a heap allocation whose address is stable for the life of the
  pin; constructing the self-reference requires an `unsafe` block that asserts
  the pointee does not move;
* safely usable operations would be `&T`, `&mut T` only where the pointee is
  known not to move (a `!Unpin`-like marker), and explicit `Drop`;
* moving the `Pin` itself moves only the pointer, never the pinned bytes.

Such a design needs a policy for destructors of pinned values, a way for the
compiler to enforce the no-move rule through moves and container growth, and an
ORC story for cycles through the pinned allocation. That is a language-model
project on the scale of v2.7's borrow-model completion, so it is not scheduled
for 2.x. Index handles cover most of the practical demand today.

## Consequences

* The compiler keeps the simple move model and the borrow checker stays
  conservative; no new soundness obligations are added in 2.6.
* Programs that want zero-copy views keep the owner outside the view type, or
  use indices. This is the shape the fifth v2.6 real program demonstrates.
* A future pin-like API can be added without breaking existing code, because
  the restriction is an error today rather than a semantic promise.

## Alternatives considered

* **Allow the shape and trust the programmer.** Rejected: it would make safe
  code unsound and contradict the ORC model's central promise.
* **Move the value to a stable heap address automatically.** Rejected: it
  changes the cost and aliasing model of every aggregate and still needs a
  no-move rule after construction.
* **Make the borrow checker understand self-loans now.** Rejected for 2.x: the
  loan target model would need paths rooted at the owning value and lifetime
  relations, which is v2.7 work at the earliest, and it still leaves the move
  problem unsolved.

## References

* [ROADMAP.md v2.6 contract](../ROADMAP.md#v26---borrowed-containers-contract-frozen-2026-11-29)
* [RFC 0006: References in owned containers](../rfcs/0006-references-in-owned-containers.md)
* [docs/language/limitations.md](../docs/language/limitations.md)