# lsaca RFCs

This directory holds design proposals for language, library and tooling
changes that are not yet documented behaviour. The process is described in
[ROADMAP.md](../ROADMAP.md#work-process).

## Process

1. Copy the template below into `rfcs/NNNN-short-title.md`, where NNNN is the
   next free number.
2. Open a pull request with the proposal. Discussion happens on the pull
   request.
3. An accepted RFC is added to the release contract in ROADMAP.md and gets a
   milestone. A rejected RFC stays in the tree with its reason, so the decision
   is not lost.
4. An RFC that changes a shipped language rule also names the deprecation
   window required by the version policy.

RFCs are small: two or three pages of plain markdown, no tooling.

## Template

```markdown
# NNNN: Title

* Status: proposed
* Target release: v2.x (or "backlog")
* Author: name, date

## Summary

One paragraph: what changes and for whom.

## Motivation

The concrete programs or workflows that are blocked today, with examples of the
workaround that exists now.

## Design

Syntax, semantics, diagnostics, interaction with the memory model (ORC), code
generation, runtime and standard library. Include the error codes that will be
introduced or changed.

## Drawbacks

What becomes harder, slower or more complex, including compile time, runtime
cost, API surface and documentation cost.

## Alternatives

The options that were considered and why this one wins.

## Compatibility and migration

What breaks, what keeps working with a deprecation warning, and for how long.

## Unresolved questions

What the RFC does not settle.
```

## Accepted RFCs

Architecture decisions that outlive one release are recorded in
[adr/](../adr/README.md).

- [0002: HashMap entry API](0002-hashmap-entry.md) - its probe-position
  design was superseded by RFC 0008, and v2.8 ships a narrower
  standard-library `Entry` that reuses the existing accessors, so this RFC is
  historical.
- [0003: Derive, operators and formatting protocols stay closed in 2.x](0003-derive-and-protocols.md)
  - the protocol decisions and their boundary conditions.
- [0004: Concurrency stays out of 2.x](0004-concurrency.md) - the 2.x
  single-threaded contract; [ADR 0002](../adr/0002-concurrency.md) records the
  v3.0/v3.1 decision and implementation is scheduled for v3.1.

- [0005: Controlled unsafe, raw pointers and C FFI](0005-controlled-unsafe-and-ffi.md)
  - accepted for v2.5: the minimum escape hatch, the FFI-safe boundary and the ORC
  invariants unsafe code must preserve.
- [0006: References in owned containers](0006-references-in-owned-containers.md)
  - accepted for v2.6: shared references inside `Vec`, `Box`, arrays, `Option`
  and `Result`, with the two borrow-checker loan leaks as prerequisites.
- [0007: References in user-defined storage and closures](0007-references-in-user-storage-and-closures.md)
  - accepted for v2.7: tuples, user structs/enums, borrowed `collect` and
  shared-reference closure captures, with the `E0392` false positive fixed.
- [0008: Borrowed map values and the Entry API](0008-borrowed-map-values-and-entry.md)
  - accepted for v2.8: shared references as `HashMap` values with whole-map
  loans, mutable access rejected for borrowed values, and a pure-stdlib
  `Entry` surface.
- [0010: Implicit reference-field lifetimes](0010-implicit-reference-field-lifetimes.md)
  - accepted for v2.9: user-defined types may omit lifetime parameters on
  reference fields, the annotated form remains accepted, and no region solver
  or new diagnostic code is added.

Open candidates for a future decision: the UFCS call form (implemented or
diagnostic only; it is diagnostic only today, deviation 19).
