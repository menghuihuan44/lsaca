# lsaca STATUS

Completion matrix for the release train in [ROADMAP.md](ROADMAP.md).
Baseline: version 3.0.0 (2026-12-07); see
[CHANGELOG.md](CHANGELOG.md) for the user-visible history. Every row marked complete must be traced to tests
and to a documentation anchor; scripts/check_status.py enforces that and is run
in CI.

## How to read this file

| State | Meaning |
| --- | --- |
| complete | Every applicable layer of the definition of done is implemented, tested and documented |
| partial | It exists and is documented, but at least one layer or API gap remains; the gap names its target release |
| missing | Designed and documented, not implemented; the target release is named |
| deliberate | It will not be implemented as designed; the reason is recorded in docs/language/deviations.md |

A row may mix states; the state column records the weakest applicable one.

## Language and semantics

| Area | State | Gap or note | Target |
| --- | --- | --- | --- |
| Lexing, literals, escapes, comments | complete | Unicode identifiers, nested block comments, all escape forms | - |
| Type system and casts | complete | No i128/u128; no cast to bool (deliberate) | - |
| Operators and overflow | complete | Debug builds panic on overflow; release builds wrap; div by zero always panics | - |
| Statements and control flow | complete | `break value` gives the loop expression that value since 2.4.0; a value in a while/for break is E0571 and `continue value` is E0308 | - |
| Functions and function values | complete | No overloading; function values are move-only and not comparable | - |
| Structs, enums, impl, tuple and unit structs | complete | impl Copy and impl Clone rejected because both are derived | - |
| Ownership, moves, Drop | complete | Partial moves since 2.3.0, all-or-nothing: a pattern that binds an owning value moves the whole aggregate and the source becomes unavailable (deviation 15); no explicit drop() | - |
| Borrow checker | complete | Conservative: whole-container and whole-aggregate borrows; two mutable borrows of the same place in one expression rejected; &mut of a struct with a heap or reference field works. The two v2.5 loan leaks are closed, and loans follow tuples, user aggregates, collected Vec<&T> values, closures that capture shared references and, since 2.8.0, HashMap values; no known soundness gap remains | - |
| References in aggregates | partial | Shared references are payload of Vec, Box, [T; N], Option, Result, tuples, user-defined structs and enums and HashMap values, including nested combinations, and may appear as fields, locals, parameters and returns since 2.7.0 (HashMap values since 2.8.0); a reference field may omit its lifetime annotation since 2.9.0 (the older annotated form is accepted); closures may capture shared references with loan tracking. Still E0498: Rc payloads, mutable-reference elements and mutable-reference closure captures | later releases |
| Lifetimes | partial | Lightweight only: reference-field annotations are optional since 2.9.0; no variance, no outlives relations, no named-lifetime equality; a 'static field lifetime is rejected; a lifetime used as a user-type argument counts as used since 2.7.0 | later releases |
| Generics | partial | Monomorphized and late-checked; no where clauses, associated types, const generics or default parameters; unused parameters accepted; 128-instantiation depth limit | later releases |
| Traits | partial | No associated functions, associated types, associated constants, supertraits or generic methods; default bodies since 2.0; protocol boundaries fixed by RFC 0003 | later releases |
| Trait objects | complete | Only behind Box, Rc, & or &mut; no upcasting; no equality or ordering (E0369) | - |
| Pattern matching | complete | Array, slice and @ patterns since 2.4.0, with Rust-compatible slice exhaustiveness; no ref patterns; integer range patterns only | - |
| Closures | complete | Capture by value; move accepted but has no effect; shared-reference captures are allowed and loan-tracked since 2.7.0, mutable-reference captures are E0498; no recursive closures or Fn traits | - |
| Modules and visibility | complete | pub(super), pub(in path) and module aliases since 2.4.0; glob imports rejected | - |
| Packages | complete | Path dependencies only; no registry, git, workspaces, features or lockfile | - |
| Macros and attributes | deliberate | Builtin formatting/assertion macros and vec! only; RFC 0003 fixes the boundary: no macro_rules!, derive or attributes in 2.x | - |
| Method call form (UFCS) | deliberate | Type::method(&value) is rejected with E0599 and a call-it-on-a-value note; the refusal was confirmed in RFC 0003 | - |
| Unsafe and FFI | complete | Controlled unsafe, raw pointers, extern "C" with FFI-safe checking, repr(C) structs, unions and CString/CStr/MaybeUninit since 2.5.0; no function pointers, variadics, managed types across FFI, #[link] or repr(packed/align/transparent) | - |
| Threads, Send, Sync | missing | Single-threaded through v3.0; Rc is non-atomic; [ADR 0002](adr/0002-concurrency.md) schedules opt-in concurrency (Arc, Send/Sync, threads) for v3.1 | v3.1 |

## Standard library

| Module | State | Gap or note | Target |
| --- | --- | --- | --- |
| core (Option, Result, Iterator) | complete | The Rust combinators listed in deviation 12 are present since 2.3.0; no blanket From<T> for T, no Into, no Try | - |
| string, str | partial | parse::<T> accepts only i64 and f64; no String::from_utf8 family | later release |
| char | complete | Unicode 16.0.0 classification and case conversion since 2.3.0; to_uppercase/to_lowercase return one char (closest scalar, deviation 20) | - |
| vec | complete | Borrowed iteration since 2.3.0: iter() yields &T, iter_mut(), into_iter(), and for over &Vec/&mut Vec/&[T] | - |
| iter | complete | rev and flat_map since 2.3.0; no size_hint (deliberate) | - |
| HashMap | complete | Borrowed iteration, keys/values, HashMap::from and HashSet::from since 2.3.0; get_or_insert and get_or_insert_with since 2.4.0; shared references as values with whole-map loans and the Entry API (entry, or_insert, or_insert_with, and_modify) since 2.8.0; mutable access to borrowed values is E0498; keys limited to integers, bool, char and String | - |
| HashSet, BTreeSet, BTreeMap, VecDeque, BinaryHeap | complete | Surface extended in 2.4.0 (from/to_vec, get_mut, first_key/last_key, extend, with_capacity, front/back) | - |
| fmt | partial | No named or indexed arguments, no integer bases; precision and flags have documented limits | later release |
| math | complete | Float constants and free functions | - |
| io | complete | Read/Write/Seek/BufRead, BufReader/BufWriter and text helpers since 2.3.0; File implements all four traits; no async or non-blocking I/O | - |
| fs | complete | Path/PathBuf and directory iteration since 2.3.0; no recursive walker | - |
| net | complete | TCP and UDP since 2.4.0, including SocketAddr; no TLS or DNS | - |
| time | partial | Clocks, Duration, Instant and SystemTime; no time-zone database or date formatting | later release |
| env | complete | Variables and arguments | - |
| process | complete | args, exit and Command since 2.4.0 (arg/args/current_dir/status/output, ExitStatus, Output) | - |
| error | complete | Error trait with source; io and parse errors implement it | - |

## Tooling and delivery

| Area | State | Gap or note | Target |
| --- | --- | --- | --- |
| CLI (run, build, emit-c, check, test, fmt, new, init, add, remove, tree, clean, doc, version, help) | complete | Direct backend default; --cmake opt-in; package tests run tests/*.ls as ordinary programs with --filter/--exact/--skip selection; check --all-targets type-checks and build --all-targets builds the root and every test; new/init create binary packages or libraries with --lib and accept --name; add/remove edit path dependencies in the nearest manifest; tree prints the resolved dependency tree without building and accepts --depth N; doc opens the published documentation | - |
| Build cache | complete | Content hash plus cached runtime objects; cache-root probing | - |
| Package manager | complete | lsaca.toml subset, path dependencies, lsaca new/init with --lib and --name, lsaca add/remove for manifest edits, lsaca tree with --depth to inspect the resolved graph | - |
| Formatter | complete | Crate mode since 2.4.0 (every module of a package, --check, --stdout) | - |
| Benchmarks | complete | 26 executed and 3 compile-only workloads, oracle-checked, results archived in benchmarks/results/archive/v3.0/; speed guard in CI | - |
| Documentation site | complete | Pages generated from docs/ by scripts/docsite.py | - |
| CI | complete | Formatting, clippy, tests, docs, runtime smoke, generated C, sanitizers, site, docs drift, status traceability, real programs, benchmark guard | - |
| Diagnostic code index | complete | All diagnostic codes indexed in docs/language/31-error-codes.md and checked by scripts/check_error_index.py | - |
| Conformance traceability | complete | Every complete row is traced to tests and a docs anchor; checked by scripts/check_status.py | - |
| Real-program CI gate | complete | examples/programs/json.ls, markdown.ls, lisp.ls, wordstats.ls and lineindex.ls run in CI with golden output and a C comparison | - |

## Test baseline at 3.0.0

* 1,080 library unit tests, 22 end-to-end tests, 2 module audits, 123 robustness
  tests, 1 v2.3 feature test, 1 v2.4 feature test, 1 v2.5 feature test, 4 v3.0
  contract tests and 69 CLI tests, 1,303 in the workspace;
* the C runtime smoke suite, 121 checks;
* the FFI acceptance suite in crates/lsaca/tests/programs/cffi/ (6 positive
  programs with golden output, 11 negative programs), also run under
  AddressSanitizer and UndefinedBehaviorSanitizer;
* the generated-C checker and the documented-example runner are rerun at every
  release and reported in the release notes;
* 26 executed benchmark workloads plus 3 compile-only workloads; the official
  results are archived in benchmarks/results/archive/v3.0/.

The v3.0.0 contract is frozen in [ROADMAP.md](ROADMAP.md); the release checklist
below records the evidence.

## v3.0 closure checklist

- [x] the language is specified as single-threaded: one program thread,
      non-atomic `Rc<T>`, collector on the program thread, and
      `crates/lsaca/tests/v30_contract.rs` rejects `std::thread`,
      `thread::spawn`, `Arc`, `Send`, `Sync`, `Mutex` and the atomics modules
- [x] the subtraction audit is recorded in
      [docs/development/subtraction-audit-3.0.md](docs/development/subtraction-audit-3.0.md),
      its removals keep tests and documentation pointers, and the retained
      candidates carry a reason
- [x] the workspace builds and the full test suite passes on Rust 1.100.1 and the
      2024 edition; accepted 2.9 programs still compile with no deprecation
      warning
- [x] the reference, limitations, deviations, roadmap, unsafe/FFI page, tutorial
      and README state the 3.0 boundary and the v3.1 direction; docs drift, link,
      prose, status, tutorial, limitation and error-index gates are green
- [x] the official benchmark matrix is archived under
      `benchmarks/results/archive/v3.0/`; the median is within 1.3x C, no runtime
      median regressed more than 10%, no cold-build median more than 20%, and a
      same-host A/B run against v2.8.0 backs the result
- [x] the workspace is 3.0.0, the CHANGELOG and STATUS rows are final, the docs
      site rebuilds from this tree, and `v3.0.0` is tagged locally

## v2.9 closure checklist

- [x] implicit reference fields are accepted in structs, tuple structs, enums,
      nested containers, generic user types and `HashMap` values, and the older
      annotated form still compiles
- [x] `'_`, `'static`, undeclared and unused lifetimes report `E0106`, `E0498`,
      `E0261` and `E0392` respectively, with no new diagnostic code
- [x] field construction and projection keep the loan; moving or dropping a live
      referent is `E0505`; a multi-input aggregate return keeps every reference
      input alive
- [x] unit and borrow tests cover the accepted and rejected forms, existing e2e
      and runtime fixtures cover reference-carrying view storage, and the
      limitations gate has matching acceptance and rejection cases
- [x] the language reference, limitations, deviations, roadmap, tutorial,
      README, STATUS and CHANGELOG are updated; docs drift, link, status,
      tutorial, limitation and error-index gates are green
- [x] the workspace is 2.9.0, the CHANGELOG and STATUS rows are final, the
      benchmark results are archived under `benchmarks/results/archive/v2.9/`,
      the docs site rebuilds from this tree, and `v2.9.0` is tagged locally

## v2.8 closure checklist

- [x] HashMap values accept the v2.7 storage grammar: direct, Vec, Box, array,
      Option, Result, tuple, user struct/enum and nested HashMap values, with
      exact-output runtime tests; mutable-reference values stay `E0498`
- [x] insert and HashMap::from adopt value loans; moving or dropping a referent
      while the map is live is `E0505`; `clear` releases the map's loan
- [x] a returned map, a removed value and the old value of a replacing insert
      keep the documented conservative loans; the loan ends at the owner's last
      use
- [x] get_mut, get_or_insert, get_or_insert_with and entry on a map of borrowed
      values are `E0498` with the documented message
- [x] Entry works for owned values: key, or_insert, or_insert_with, and_modify
      and the map is usable again after the entry's last use; the entry is bound
      before use because a &mut-self method cannot chain on a temporary
- [x] the generated C for construction, insertion, lookup, removal, clear,
      iteration, entry use and whole-map moves compiles warning-free, the
      collector still skips references, and FFI behavior is unchanged
- [x] the excluded positions are still rejected with the documented codes and
      the error-index count is unchanged; the limitation truth gate covers every
      new acceptance and rejection
- [x] the language reference, limitations page, stdlib map page, tutorial,
      STATUS.md and CHANGELOG.md are updated; docs drift, link, status,
      limitation, tutorial and error-index gates are green
- [x] benchmarks are rerun against the v2.7 archive with the new borrowed-map
      workload and archived under `benchmarks/results/archive/v2.8/`; a
      same-host A/B against tag `97be176` measured a median runtime ratio of
      0.920 and a median cold-compile ratio of 0.908, with no cold-build
      workload above the 20% tolerance
- [x] the documentation site is rebuilt from this tree and `v2.8.0` is tagged
      locally
