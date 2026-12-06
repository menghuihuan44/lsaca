# 0002: Opt-in concurrency, implemented after v3.0

* Status: accepted
* Target release: v3.0 (decision only); v3.1 (implementation)
* Author: lsaca maintainers, 2026-12-06

## Context

lsaca 2.x is single-threaded by contract. The compiler has no `Send`, `Sync`,
`Arc`, thread API or atomics, the standard library has no synchronization
primitives, and the ORC runtime keeps its reference counts and cycle collector
in plain non-atomic globals. [RFC 0004](../rfcs/0004-concurrency.md) recorded
that 2.x would not grow threads opportunistically and that v3.0 is the first
release allowed to change the memory model.

The project has decided not to spend that window on a half-finished concurrency
runtime. v3.0 is instead a deliberately narrow major release: it freezes the
single-threaded contract, proves it with a release test, and spends its budget
on stability and the 1.3x performance target. Concurrency is still wanted, but
it is added one minor later as an opt-in, additive feature. This ADR records
the model so that v3.1 can implement it without reopening the memory-model
question.

Two properties drive the decision. First, `Rc<T>` must stay non-atomic: making
every reference count atomic would tax every existing program for a feature
most of them do not use. Second, the ORC collector must never traverse a graph
that another thread is mutating. Both are preserved by keeping `Rc<T>`
thread-local and by suspending cycle collection while more than one thread is
alive.

## Decision

### v3.0: the single-threaded contract

v3.0 ships no thread API, no `Arc`, no `Send` or `Sync`, no mutex, and no
atomics. `Rc<T>` stays non-atomic and the collector runs on the program thread.
v3.0 adds no language surface and makes no breaking language change: the major
number marks the memory-model commitment, not a permission to break accepted
code. Every 2.8 program must compile and run unchanged.

The contract is documented in the language and runtime reference and enforced
by a release test that requires the compiler to reject `thread::spawn`, `Arc`,
`Send` and `Sync`. The full scope and exit criteria are frozen in
[ROADMAP.md](../ROADMAP.md).

### v3.1: opt-in concurrency

Concurrency is additive in v3.1. No existing type changes meaning and no
accepted program stops compiling. The model has five parts.

#### 1. Two shared-ownership handles

* `Rc<T>` keeps a non-atomic count and is neither `Send` nor `Sync`. It cannot
  cross a thread boundary, so an `Rc` cycle cannot become a cross-thread cycle.
* `Arc<T>` adds an atomic shared-ownership handle. `Arc<T>` is `Send` and `Sync`
  exactly when `T` is `Send` and `Sync`. It has a strong count only in the first
  release; `Weak` is not part of v3.1.
* `Arc` cycles leak, as they do in Rust. The cycle collector is an ORC feature
  for `Rc` graphs, not an `Arc` garbage collector.

#### 2. Compiler-derived capabilities

`Send` and `Sync` are compiler-derived auto traits, not user-implementable
traits. They are structural and are computed for every type:

* scalars, `String` and other owned runtime values are `Send` and `Sync`;
* `Vec<T>`, `Box<T>`, arrays, `Option<T>`, `Result<T, E>`, tuples, structs and
  enums are `Send`/`Sync` when their components are;
* `Rc<T>` is neither; `Arc<T>` requires `T: Send + Sync`; `Mutex<T>` is `Send`
  and `Sync` when `T: Send`, and its guard is not `Send`;
* `&T` is `Send` when `T: Sync` and `Sync` when `T: Sync`; `&mut T` is
  `Send` when `T: Send` and `Sync` when `T: Sync`;
* raw pointers and `extern "C"` function pointers are neither `Send` nor
  `Sync`, because the language cannot prove what they point at;
* a bare `dyn Trait` is conservatively neither `Send` nor `Sync`; trait objects
  with `+ Send`/`+ Sync` are not part of the first release;
* a closure is `Send`/`Sync` when its captured environment is. Closures still
  capture by value and there are still no `Fn`/`FnMut`/`FnOnce` traits.

The capability rules are checked at thread-creation and mutex boundaries, not
by adding runtime checks.

#### 3. Threads

The first surface is `std::thread::spawn` plus `JoinHandle<T>`:

* `thread::spawn` accepts a function value `fn() -> T` whose captured
  environment is owned, contains no references anywhere in its types, and is
  `Send`; `T` must also be `Send` and contain no references. Rejecting borrowed
  captures and borrowed returns is what makes the call sound without a `'static`
  bound, which the lifetime system does not have; a returned borrow would dangle
  when the thread's state is dropped at join.
* The call returns a `JoinHandle<T>`; `.join()` consumes the handle and returns
  the thread's `T` when the thread finishes normally.
* A panic aborts the process with exit code 101, as it does today. There is no
  unwinding across threads, no poisoning that a program can observe, and no
  `join` error value.
* Scoped threads and borrowed captures are deferred: they need a lifetime
  relationship that the current erased-lifetime model cannot express.

#### 4. Shared mutation

`std::sync::Mutex<T>` is the first synchronization primitive. The exact guard
shape is left to RFC 0009, but the constraints are fixed: `Mutex<T>` is `Send`
and `Sync` when `T: Send`; the guard is not `Send`; dropping the guard unlocks;
and a panic aborts rather than poisoning the mutex. Atomics, `RwLock`,
condition variables, channels and async are later work.

#### 5. The ORC runtime

* Before the first `thread::spawn`, the runtime keeps its current no-locking
  fast path.
* Once a thread is created, ORC reference-count and copy-on-write metadata
  operations take one global runtime lock. `Arc` counts are atomic; `Rc` counts
  remain non-atomic and never leave their thread.
* The cycle collector runs only when exactly one runtime thread is registered.
  While any spawned thread is alive, collection is deferred; it resumes when the
  program is single-threaded again. There is no stop-the-world handshake and no
  cross-thread traversal. The cost is delayed reclamation in a long-running
  multithreaded phase; those cycles are reclaimed when the program returns to
  one thread (or at process exit).
* Threads created outside lsaca, for example by C code through FFI, are outside
  the runtime and must not touch managed values. The existing FFI rule that
  managed values never cross the boundary continues to apply.

## Compatibility and migration

* Every 2.8 and 3.0 program compiles unchanged in v3.1. `Rc<T>` keeps its
  semantics, including non-atomic counts and single-threaded cycle collection.
* The new names live in `std::thread`, `std::sync` and `std::marker` and are
  imported explicitly; the prelude does not gain `Arc`, `Mutex`, `Send` or
  `Sync` by default. This avoids silently shadowing user types named `Arc` or
  `Send` and keeps the minor release source-compatible.
* Programs that never spawn a thread pay no lock on the ORC fast path and no
  new type-checking cost beyond computing the capabilities.
* Concurrent code can be introduced file by file; there is no crate-wide
  switch and no runtime mode that changes existing semantics.

## Consequences

* Threads arrive one minor later than the original roadmap sketch, but v3.0
  ships on a smaller, testable surface and the concurrency design is not being
  improvised inside a stability release.
* Keeping `Rc` non-atomic preserves single-threaded performance; the price is
  that sharing must use `Arc` explicitly and that `Rc` values cannot cross
  threads.
* Deferring cycle collection while threads are alive can grow memory in a
  long-running multithreaded program. This is documented and bounded by the
  program's own join points; it is the main tradeoff of the first release.
* Borrowed captures and scoped threads are absent, so a thread cannot borrow
  the spawning stack. Moving owned data or an `Arc`/`Mutex` handle is the
  supported pattern.
* `Arc` cycles and `dyn Trait` capabilities remain open; the first release
  deliberately does not solve them.

## Alternatives considered

* **Add concurrency in v3.0.** Rejected: the performance target, the subtraction
  audit and an unproven threading runtime would compete for the same release,
  and the failure mode is a memory-safety bug in the flagship major release.
* **Never add concurrency.** Rejected: the language is aimed at systems work,
  and the roadmap and RFC 0004 already promise a decision.
* **Make `Rc` atomic and reusable across threads.** Rejected: it taxes every
  program, removes the single-threaded fast path and makes the collector
  question harder, not easier.
* **Stop-the-world collector with per-thread heaps.** Deferred: sound in
  principle, but it needs safepoints, a runtime ABI and a much larger test
  matrix. The deferred-collection rule gets a safe first release without
  closing the door on a later collector.
* **Scoped threads in the first release.** Rejected for v3.1: it needs a
  lifetime relationship for borrowed captures that the current model cannot
  express. Owned captures cover the common move-a-handle pattern.

## Open questions for RFC 0009

RFC 0009 must freeze the detailed v3.1 surface before the v3.1 contract is
written. At minimum it must decide:

* the exact `Mutex` guard API and how a guard exposes `&mut T`;
* the exact `Arc` API and layout, and when `Weak` arrives after the first
  release;
* the exact `Send`/`Sync` rules for `dyn Trait`, function values and external
  types;
* the runtime ABI for thread registration, the global ORC lock and deferred
  collection;
* the ThreadSanitizer job, the concurrency test corpus and the diagnostics for
  rejected captures;
* whether `thread::spawn` also accepts a named function item and how its
  captures are described in diagnostics.

## References

* [RFC 0004: Concurrency stays out of 2.x](../rfcs/0004-concurrency.md)
* [ROADMAP.md](../ROADMAP.md) - the frozen v3.0 contract and v3.1 direction
* [ADR 0001: Self-referential structures](0001-self-referential-structures.md)
