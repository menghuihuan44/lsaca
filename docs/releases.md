# Release history

This page records what each 2.x and 3.x release added and where the detailed record
lives. For the rules a release must satisfy, see the contracts in the
[roadmap](language/16-roadmap.md); for the current release status and test
tracing, see [STATUS.md](../STATUS.md).

The current release is 3.0.0. It is a stability release, not a language
change: 3.0 is specified as a single-threaded language, the release gate in
`crates/lsaca/tests/v30_contract.rs` keeps threads, `Arc`, `Send`, `Sync`,
`Mutex` and atomics out of the surface, and the
[subtraction audit](development/subtraction-audit-3.0.md) records the
internal cleanup. No program accepted by 2.9.0 changes behaviour. Concurrency is
additive in v3.1, as [ADR 0002](../adr/0002-concurrency.md) decides. The frozen
scope is in [ROADMAP.md](../ROADMAP.md).

| Version | Theme | Highlights |
| --- | --- | --- |
| 3.0.0 | Single-threaded stability | One program thread, non-atomic `Rc<T>` and the collector on the program thread, enforced by a release test that rejects `std::thread`/`thread::spawn`, `Arc`, `Mutex` and atomics and checks that `Send`/`Sync` are not types; subtraction audit recorded; development moved to Rust 1.100.1 and the 2024 edition; an empty first allocation removed from `format!`; no language surface change |
| 2.9.0 | Implicit reference-field lifetimes | A struct, tuple struct or enum that stores a reference no longer declares a lifetime parameter or annotates the field; the older annotated form stays accepted; loan tracking is unchanged, including every reference-carrying input of an aggregate return; `&'_ T` remains E0106, `'static` E0498, an undeclared lifetime E0261 and an unused parameter E0392 |
| 2.8.0 | Borrowed map values and Entry | Shared references stored as `HashMap` values (directly and through the v2.7 storage grammar, including nested maps); whole-map loans adopted by `insert`/`from`, released by `clear`, and inherited by returned maps and removed or replaced values; `Entry`/`or_insert`/`or_insert_with`/`and_modify`; mutable access to borrowed values rejected with E0498 |
| 2.7.0 | Composition and closures | Shared references stored in tuples and user-defined structs/enums as well as the v2.6 containers; `.collect::<Vec<&T>>()`; closures capture shared references with loan tracking; user aggregates adopt loans and block moving a live referent; the E0392 false positive for lifetimes used only as type arguments fixed; E0498 narrowed |
| 2.6.0 | Borrowed containers | Shared references stored in `Vec`, `Box`, fixed-size arrays, `Option` and `Result` (including nested combinations) in fields, locals, parameters and returns; aggregate loan tracking through construction, `push`/`insert`, copy-out, iteration, `clear` and drop; the two stored-reference loan leaks closed; E0498 narrowed |
| 2.5.0 | System foundation | `unsafe` blocks and `unsafe fn`, raw pointers, `extern "C"` declarations, `repr(C)` structs and unions, `CString`/`CStr`/`MaybeUninit`, sanitizer and generated-C gates |
| 2.4.0 | Tool-grade language | Array, slice and `@` patterns; `break value`; collection entry idioms and a denser collection/iterator API; `process::Command`, `SocketAddr`, `UdpSocket`; `pub(super)`/`pub(in path)` and module aliases; package-aware `lsaca fmt` |
| 2.3.0 | Close the promises | Partial moves; borrowed iteration; HashMap iteration and `from`; `Read`/`Write`/`Seek`/`BufRead` traits and buffered I/O; `Path`/`PathBuf` and directory iteration; Unicode classification; Option/Result completion; diagnostic index, status and docs-drift gates; real-program gate |
| 2.2.0 | Arrays, labels, lifetimes | Arrays `[T; N]` with repeat literals; labelled loops; direct reference fields with lightweight lifetimes; `From` and `?` conversion; `lsaca fmt` |
| 2.1.0 | Rust alignment | `i32` as the default integer, `usize` lengths and indices, `&str` text parameters; tuple and unit structs; `mut` parameters; typed `parse` errors; the Rust-shaped standard-library surface |
| 2.0.0 | Standard library as a crate | `std` moved out of the compiler; `isize`/`usize`; trait objects; slices and `str`; `extern fn` intrinsics; default trait method bodies |

The 1.x series added the core language and its memory model: ownership, moves,
`Drop` and borrowing (1.4), user-defined generics and traits plus iterators and
`HashMap` (1.5), `char` and UTF-8 strings (1.6), modules and packages (1.7),
and the `?` operator, `Box`, formatting and the borrow checker earlier in the
series.

## Where the numbers live

Each release has a frozen benchmark archive. The current results and the
methodology are on the [Benchmarks](language/21-benchmarks.md) page; the raw
tables are in `benchmarks/results/latest.md` and the per-release copies in
`benchmarks/results/archive/v2.3/`, `v2.4/`, `v2.5/`, `v2.6/`,
`v2.7/`, `v2.8/` and `v2.9/`.

## Compatibility promise

Within a major version, a minor release does not break working programs without
a deprecation cycle. v3.0 is a major release, so it could make a breaking
memory-model change; it chooses not to break accepted code. It freezes the
single-threaded contract and concurrency arrives additively in v3.1,
with `Rc<T>` semantics unchanged ([ADR 0002](../adr/0002-concurrency.md)). The
exact rules are in the [roadmap](language/16-roadmap.md#compatibility) and in
[Deviations from Rust](language/deviations.md).
