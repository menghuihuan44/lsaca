# 0004: Concurrency stays out of 2.x; v3.0 decides the memory model

* Status: accepted
* Target release: v3.0 (decision); v3.1 (implementation)
* Author: lsaca maintainers, 2026-11-27

## Summary

lsaca 2.x is single-threaded by contract. v3.0 is the first release allowed to
change the memory model; [ADR 0002](../adr/0002-concurrency.md) decides that it
keeps the single-threaded contract and that concurrency lands opt-in in v3.1:
an explicit thread API, `Send`/`Sync`-equivalent capabilities, an `Arc<T>` handle
with atomic counts, and an ORC collector that is suspended while more than one
thread is alive. Until v3.1 no language or library feature may assume threads,
and no `Rc` operation may become atomic.

## Motivation

The ORC memory model is the language's defining feature: reference counting
plus a Bacon-Rajan trial-deletion cycle collector, with copy-on-write for
strings and value semantics for aggregates. Reference counts and the collector
are plain `size_t` counters in the C runtime; making them atomic is a runtime
cost paid by every program, including the many single-threaded ones. Making
concurrency opt-in instead requires the type system to know which values may
cross a thread boundary -- that is exactly the kind of type-system change the
version policy reserves for a major release.

Starting concurrency before references in aggregates (v2.6) are finished would
also freeze two interacting designs at once: a borrowed value that may be sent
between threads is a lifetime problem the 2.x borrow checker deliberately does
not solve.

## Design (2.x constraints and the decision inputs)

### What 2.x guarantees

1. Every generated program runs one thread. The runtime does not create
   threads, and the C ABI has no locking.
2. `Rc<T>` refcounts are non-atomic; sharing an `Rc` across a thread boundary is
   not expressible because there is no thread API.
3. The cycle collector runs on the program thread; `ls_collect_cycles` is not
   reentrant across threads.
4. Blocking system calls (`io`, `net`, `process`) block the program thread.
   Async I/O, green threads and event loops are not on any roadmap.

### What ADR 0002 decides

1. **Handle split.** `Rc<T>` stays non-atomic and single-threaded; `Arc<T>` is
   a new explicit handle whose strong count is atomic. `Arc<T>` is `Send` and
   `Sync` exactly when `T` is, and it has no `Weak` in the first release.
2. **Capabilities.** `Send` and `Sync` are compiler-derived structural auto
   traits, not user-implementable traits. They are computed from the contained
   types and checked at thread-creation and mutex boundaries; a bare
   `dyn Trait`, a raw pointer and an `extern "C"` function pointer are
   conservatively neither.
3. **Threads.** `thread::spawn` takes a function value `fn() -> T` whose
   captured environment and return value are owned, contain no references and
   are `Send`. It returns `JoinHandle<T>`; `join` consumes the handle and
   returns `T`. Borrowed captures and scoped threads are deferred because the
   erased-lifetime model cannot express the relationship without a `'static`
   bound.
4. **Cycle collector.** There are no per-thread ORC heaps. Before the first
   `thread::spawn` the runtime keeps its no-locking fast path. After a thread is
   created, ORC refcount and copy-on-write metadata take one global runtime
   lock. The collector runs only while exactly one runtime thread is registered;
   collection is deferred while any spawned thread is alive and resumes after
   the program returns to one thread. No stop-the-world handshake or cross-thread
   traversal is required. Threads created outside the runtime, including C
   threads through FFI, must not touch managed values.
5. **Panics and joins.** A panic in a spawned thread aborts the process with
   exit code 101. There is no unwinding across threads, no observable poisoning
   and no join error value.
6. **Data-race detection and ABI.** CI gains a ThreadSanitizer job for the
   concurrency suite; the existing Address/UB sanitizer jobs stay. The C runtime
   grows thread registration, the global ORC lock, `Arc` counts and a `Mutex`
   wrapper behind its own headers. The `Mutex` guard API is left to RFC 0009.

### Non-decisions

* No `async`/`await`, no coroutines, no thread-local storage, no work-stealing
  runtime during 2.x.
* No `Mutex`/`RwLock` before `Arc` and capabilities exist. The v3.1 first
  release adds a mutex; `RwLock` remains later work.
* The standard library may expose blocking I/O only; a future async layer would
  be a separate RFC after v3.1.

## Drawbacks

* lsaca is not a systems-concurrency language in 2.x; some real workloads
  (servers, parallel pipelines) need multiple processes instead.
* Deferring means the collector design must be revisited in v3.1 with a much
  larger corpus of existing programs.

## Alternatives

1. **Atomic `Rc` in 2.x.** Simple type-system story (all values are shareable),
   but adds an uncontended atomic on every retain/release and fixes the
   collector cost before the capability system exists. Rejected.
2. **Concurrency in v2.5 together with unsafe/FFI.** Would let users write
   their own threads on raw pointers before the type system can describe them;
   rejected as the unsafe release is for C interop, not for bypassing missing
   safe abstractions.
3. **Single-threaded forever.** Rejected: servers and parallel data processing
   are a reasonable long-term target, so the decision is made now even though
   the implementation is later.

## Compatibility and migration

2.x and 3.0 programs keep compiling unchanged in v3.1. `Rc<T>` semantics stay
single-threaded; `Arc<T>` is a new type, not a change to `Rc`. v3.0 makes no
breaking change at all, and v3.1 is additive: the new names live in `std::thread`,
`std::sync` and `std::marker` and are imported explicitly, so the prelude does
not shadow existing user names.

## Unresolved questions for RFC 0009

* Whether capability inference for trait objects can be widened beyond the
  conservative first rule (`dyn Trait` is neither `Send` nor `Sync`).
* The exact runtime ABI for thread registration, the global ORC lock and the
  deferred-collection rule.
* The exact `Mutex` guard surface and the `Arc` API, including when `Weak`
  arrives after the first release. `Arc` cycles are documented as a leak in
  ADR 0002; a collector for them is out of scope.
