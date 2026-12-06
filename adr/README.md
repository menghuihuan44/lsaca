# Architecture decision records

Architecture decision records (ADRs) capture decisions that constrain more than
one release. An accepted ADR is not a specification: the release contract and
the RFC named by the ADR define the concrete surface.

## Records

* [0001: Self-referential structures stay out of 2.x](0001-self-referential-structures.md)
  - accepted. Decides that 2.x has no safe self-referential structures and no
  `Pin`-like attribute; future pinning work is unscheduled.
* [0002: Opt-in concurrency, implemented after v3.0](0002-concurrency.md) -
  accepted. Freezes v3.0 as a single-threaded stability release and decides the
  v3.1 model: non-atomic `Rc`, `Arc`, compiler-derived `Send`/`Sync`, owned
  thread captures, a mutex, and ORC collection deferred while threads are alive.

## Relationship to RFCs

The RFCs in [rfcs/](../rfcs/README.md) describe proposals and designs; an ADR
records a decision that must survive changes of implementation. When an ADR and
an older RFC disagree, the ADR is the later decision and the RFC is kept as
history.
