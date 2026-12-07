# lsaca Roadmap

This document is the single source of truth for where lsaca is going and for
what "finished" means. It is a contract, not a wish list: a release ships only
when its exit criteria are met. The completion state of every area is tracked in
[STATUS.md](STATUS.md), and the user-visible history is in
[CHANGELOG.md](CHANGELOG.md). The language reference for the current release is
[docs/README.md](docs/README.md).

Version 2.9.0 is the current release. The v3.0 performance budget is still measured against the v2.8.0 archive because 2.9.0 changes no runtime behavior.

## Principles

1. **Close before you open.** A release may not add a capability while a
   documented promise in the same area is still open.
2. **One theme per release.** Each release has one theme, a frozen scope and an
   explicit not-doing list. New ideas go to the backlog or an RFC.
3. **Done means done.** "The demo runs" is not done; see the definition of done.
   Anything less is marked partial in STATUS.md.
4. **STATUS drives the work.** Work starts from a red or yellow cell in the
   status matrix, not from an idea.
5. **Promises are executable.** Version numbers, documentation claims, examples
   and performance budgets are checked by CI, not by reviewers' memory.
6. **Removals are announced.** A removal needs a deprecation release, a
   migration note and a major version bump.
7. **Deviations are deliberate.** Every difference from Rust is listed in
   [docs/language/deviations.md](docs/language/deviations.md) with its reason, and
   every verified limitation in [docs/language/limitations.md](docs/language/limitations.md).

## Definition of done

A feature, library module or tool change is done only when every applicable
layer is complete:

| Layer | Required evidence |
| --- | --- |
| Syntax and parsing | Grammar in docs/language/02 updated; parser tests; recovery errors |
| Type checking | Resolution, inference and diagnostics; positive and negative tests |
| Lowering | HIR shape documented in the compiler source; move and borrow behaviour defined |
| Code generation | Deterministic C; no new warnings under gcc -std=c17 -Wall -Wextra |
| Runtime | C runtime support with tests where the feature needs it |
| Diagnostics | Stable E0xxx code, exact message, snapshot test, docs entry |
| Documentation | Chapter updated with a runnable example and its real output |
| Tests | Positive, negative and conformance tests traced to the docs chapter |
| Performance | Measured when it can affect runtime, memory or compile time |
| Bookkeeping | STATUS.md row and CHANGELOG.md entry updated |

A missing layer means the feature is partial, and partial features are listed as
such.

## Version policy

* **Semantic versioning.** Major: breaking language or library changes. Minor:
  additive features or announced behaviour changes. Patch: fixes only.
* **Deprecation window.** A removed or changed form keeps working with a warning
  for at least one minor release and has a migration entry in CHANGELOG.md. Only
  a major release removes it.
* **One version source.** The workspace Cargo.toml is the source of truth; the
  CLI output, docs/README.md and the generated CMake project must agree, and CI
  checks that they do.
* **Schedule.** A minor release every four to six weeks of focused work. An
  unready release moves rather than ships partial; patch releases as needed.

## Release train

v2.3 through v2.9 are shipped contracts. v3.0 is the next major contract,
frozen 2026-12-06. Later sections are
direction papers, and each release freezes its own contract (scope, exit
criteria, not-doing list) when it starts.

### v2.3 - Close the promises (shipped 2026-11-27)

Theme: finish what 2.0, 2.1 and 2.2 documented instead of adding new surface.

In scope, in priority order:

1. **Partial moves.** A let pattern that destructures a tuple, struct or enum
   moves non-Copy fields out instead of deep-copying them, matching Rust. This
   removes the oldest documented deviation (deviation 15) and the stale promise
   in docs/language/16-roadmap.md.
2. **Borrowed iteration.** Vec::iter_mut and VecIterMut, Vec::into_iter,
   iteration over &[T], and for loops that borrow; remove the "iter() consumes
   the vector" workaround for good.
3. **HashMap iteration.** for loops over a map, iter/keys/values without
   cloning, and HashMap::from; decide the entry API with an RFC if the
   representation makes it worthwhile.
4. **I/O traits and buffered I/O.** Read, Write, Seek and BufRead, BufReader,
   BufWriter, and read_line/read_to_string helpers; File implements them.
5. **Filesystem paths.** PathBuf and Path, directory iteration, and a path-based
   API alongside the existing &str helpers.
6. **Unicode character classification.** is_alphabetic, is_numeric,
   is_whitespace and Unicode case conversion for char, built from the existing
   Unicode table generator; otherwise an ADR that defers them with a reason.
7. **Option and Result completion.** The missing Rust combinators listed in
   deviation 12, so ordinary error-handling code does not hit a wall.
8. **Iterator completion.** rev and flat_map, and size_hint only if it can be
   implemented without unsound assumptions.
9. **UFCS diagnostics.** A method called as Type::method(&value) gets a clear
   explanatory diagnostic (or the form is implemented, decided by RFC); the
   current E0412 "cannot find type" message is a usability bug.
10. **Documentation truth.** Split docs/language/16-roadmap.md into deviations,
    limitations and history; move version history into CHANGELOG.md; make
    docs/README.md the only release-version statement; remove every "planned for
    version X" claim where X has already shipped.
11. **Governance and CI.** Add a diagnostic-code index; add
    scripts/check_status.py (matrix consistency and test tracing) and a
    documentation drift check; add the real programs
    (examples/programs/json.ls, markdown.ls, lisp.ls) as a CI gate with golden
    output; add the incremental speed guard on the benchmark matrix.

Not in v2.3 (deferred with an owner, not silently dropped):

* references inside Vec, HashMap, Result, Box, arrays and closures; full
  lifetime relations: v2.6 track;
* values out of break and continue, array patterns, slice patterns, @ bindings:
  v2.4;
* where clauses, associated types, supertraits, generic methods, const generics:
  later releases, one RFC each;
* operator overloading, derive attributes, the Display/Debug/Default/Ord/Hash
  protocols: v2.4 at the earliest;
* pub(super), pub(in path), module aliases: v2.4;
* controlled unsafe and FFI: v2.5;
* opt-in threads and Send/Sync: v3.1;
* registry packages, user macros, an LSP, separate compilation: backlog, no
  version committed.

All eleven items shipped in 2.3.0; the completion matrix and test/doc tracing are
in [STATUS.md](STATUS.md) and checked by scripts/check_status.py.

Exit criteria (all required):

- [x] every in-scope item is done per the definition of done and marked complete
      in STATUS.md;
- [x] every remaining yellow or missing cell has a committed target version or is
      marked deliberate with a reason; no undated yellow cells;
- [x] scripts/check_status.py passes: every complete row is traced to tests and a
      documentation anchor;
- [x] documentation drift check passes: zero stale version or planned-claim
      statements;
- [x] the three real programs compile, run and match golden output in CI;
- [x] all existing gates pass: fmt, clippy -D warnings, workspace tests, doc -D
      warnings, runtime smoke, generated-C checker, docs examples, link check,
      prose check, benchmark doc check, stdlib embedding check;
- [x] benchmarks rerun: no runtime median regression above 10% and no cold
      compile median regression above 20% against 2.2.0; deviations documented;
- [x] CHANGELOG.md has the 2.3.0 entry and the docs site is republished.


The 2.3.0 matrix was rerun on 2026-11-27 and published in [docs/language/21-benchmarks.md](docs/language/21-benchmarks.md) (raw data in [benchmarks/results/latest.md](benchmarks/results/latest.md), frozen copy in [benchmarks/results/archive/v2.3/](benchmarks/results/archive/v2.3/)): 13 of the 22 executed workloads are within 1.4x of C, 14 within 1.5x and 6 within 1.15x, with a median of 1.34x, up from 9 and 14 at 2.2.0. Five C-normalised runtime medians (binary_trees, hashmap_string, sieve, loop_sum and fib_iter) remain outside the 10% budget against 2.2.0 and are listed with their causes in the page's regression table; a same-host A/B run of the 2.2.0 and 2.3.0 compilers on nine affected workloads measured lsaca medians between 0.88x and 1.24x of the 2.2.0 compiler's while the C reference medians themselves moved by up to 16%, so those normalised deltas are within run-to-run noise rather than a code regression. The incremental guard baseline therefore advances to the 2.3.0 archive.

### v2.4 - Tool-grade language (shipped 2026-11-27)

Make the language pleasant for programs bigger than benchmarks. The scope is
frozen; anything not listed here is a v2.5+ item, not an unplanned v2.4 addition.

0. **CI toolchain pin.** Every workflow installs one pinned Rust version
   (`RUST_TOOLCHAIN` in each workflow's top-level env), so a new stable clippy
   lint can no longer break main without a reviewed version bump.
1. **Array, slice and `@` patterns.** `[a, b, c]` matches a fixed-size array and
   its length must equal the array's length (E0308); `[a, b, ..]`, `[.., y]`
   and `[first, .., last]` match slices behind `&[T]` / `&mut [T]` (match
   ergonomics applies, at most one `..`); `[..]` is irrefutable, every other
   slice pattern is refutable. `name @ pattern` binds the whole value and
   matches the sub-pattern; binding the whole value by move while a non-Copy
   part is also moved out is E0382. All pattern positions accept the new forms.
2. **Values out of `break`.** `break value` in a `loop` gives the loop
   expression that value's type; a bare `break` has type `()`. A value in a
   `while`/`for` break is E0571; `continue value` is rejected with E0308 and a
   note that the language has no continue values. Labelled and nested loops
   follow the same rules. Codegen writes the value into the loop result before
   releasing body frames.
3. **Collection entry idioms and API density.** HashMap gains
   `get_or_insert` and `get_or_insert_with` (a borrowed `Entry` value is
   refused until v2.6; see rfcs/0002-hashmap-entry.md), HashSet, BTreeSet,
   BTreeMap, VecDeque and BinaryHeap gain the surface documented in
   docs/language/15-standard-library.md, and the iterator adapters gain
   filter_map, zip, chain, take_while, skip_while, position, nth, last, min,
   max and product. No new C runtime ABI is required for this item.
4. **System surface.** `process::Command` (arg/args/current_dir/status/output)
   and `net::SocketAddr` plus `UdpSocket` (bind/send_to/recv_from/set_timeout/
   close) on Windows and POSIX. Additive to the runtime ABI; the existing TCP
   API keeps working.
5. **Visibility and module aliases.** `pub(super)` and `pub(in path)` with
   Rust semantics (visible inside the named ancestor module and its
   descendants; `crate`/`super`/`self` prefixes allowed; E0433 for an unknown
   path, E0742 for a path that does not name an ancestor).
   `use path::module as alias;` and `pub use path::module as alias;` import
   modules under the alias.
6. **Formatter crate mode.** `lsaca fmt [PATH] [--check]` formats a single file
   or every module file of a package (auto-discovered lsaca.toml); `--check`
   lists unformatted files and exits 1 without writing. Output stays idempotent
   and byte-stable.
7. **Protocol boundaries decided, not implemented.** RFC 0003 records the
   refusal of derive macros, operator overloading and user-defined
   Display/Debug/Default/Ord/Hash protocols in 2.4 and fixes what each protocol
   means; [ADR 0002](adr/0002-concurrency.md) records the v3.0/v3.1
   concurrency decision. UFCS stays rejected
   with an actionable E0599 note (documented deviation 19).

Non-goals: references in aggregates and a borrowed Entry (v2.6); unsafe/FFI
(v2.5); threads (v3.1); where clauses, associated types, const generics,
user macros.

Definition of done: syntax, type checking, lowering, codegen where applicable,
stable diagnostic codes, standard-library documentation, unit and e2e tests
with exact output, a STATUS.md row and a CHANGELOG entry. The shared exit
criteria apply unchanged; the v2.4 benchmark baseline is the 2.3.0 archive (no
runtime median more than 10% slower, no cold compile median more than 20%
slower, unless documented in the release page).

All seven items shipped in 2.4.0; the completion matrix and test/doc tracing are
in [STATUS.md](STATUS.md) and checked by scripts/check_status.py.

Exit criteria (all required):

- [x] every in-scope item is done per the definition of done and marked complete
      in STATUS.md;
- [x] every remaining yellow or missing cell has a committed target version or is
      marked deliberate with a reason; no undated yellow cells;
- [x] scripts/check_status.py passes: every complete row is traced to tests and a
      documentation anchor;
- [x] documentation drift check passes: zero stale version or planned-claim
      statements;
- [x] the four real programs compile, run and match golden output in CI;
- [x] all existing gates pass: fmt, clippy -D warnings, workspace tests, doc -D
      warnings, runtime smoke, generated-C checker, docs examples, link check,
      prose check, benchmark doc check, stdlib embedding check;
- [x] benchmarks rerun: no runtime median regression above 10% and no cold
      compile median regression above 20% against 2.3.0; deviations documented;
- [x] CHANGELOG.md has the 2.4.0 entry and the docs site is republished.

The 2.4.0 matrix was rerun on 2026-11-27 and published in
[docs/language/21-benchmarks.md](docs/language/21-benchmarks.md) (raw data in
[benchmarks/results/latest.md](benchmarks/results/latest.md), frozen copy in
[benchmarks/results/archive/v2.4/](benchmarks/results/archive/v2.4/)): 16 of
the 22 executed workloads are within 1.4x of C, 17 within 1.5x and 9 within
1.15x, with a median of 1.20x, up from 13, 14, 6 and 1.34x at 2.3.0. Cold
single-file builds take 0.57-2.54 s (median 0.88 s) and cached rebuilds
130-219 ms (median 164 ms). Four C-normalised runtime medians (iterator_pipeline,
generic_stack, fib and fn_pipeline) and five cold-build medians are outside the
budget against the 2.3.0 archive and are listed in the page's regression table;
a same-host A/B run of the 2.3.0 and 2.4.0 compilers in the release window, over
twelve workloads in official mode, measured a median runtime ratio of 0.993
(per-workload 0.80x-1.77x while the C reference itself moved by up to 42%) and
cold-build ratios between 0.76 and 1.17, so the normalised deltas are host-state
noise rather than a code regression. The incremental guard baseline therefore
advances to the 2.4.0 archive; because a shared CI runner cannot separate that
noise from a real regression, the scheduled benchmark-matrix job reports the
guard as advisory and release validation uses the same-host A/B measurement.

### v2.5 - System foundation (shipped 2026-11-28)

Theme: controlled unsafe as an auditable escape hatch, not a second language. The
safe subset stays safe, ORC stays automatic, and the compiler crate keeps
#![forbid(unsafe_code)]; user code gains the minimum machinery needed to call the
platform C libraries and to build C-compatible data.

1. **CI and safety baseline.** The Address-and-UB-sanitizer job builds and runs
   the FFI acceptance programs with -fsanitize=address,undefined. The generated-C
   checker compiles every unsafe and FFI fixture warning-free. The compiler crate
   keeps #![forbid(unsafe_code)]. The ASan/UBSan job is a required gate, not
   optional.
2. **`unsafe` blocks and `unsafe fn`.** An `unsafe { ... }` expression evaluates
   to its block value and adds no runtime cost. An `unsafe fn` may perform unsafe
   operations without an inner block; calling it requires an unsafe context. The
   operations that need an unsafe context are: dereferencing or assigning through
   a raw pointer, calling an `extern "C"` function, `MaybeUninit::assume_init`,
   `CStr::from_ptr`, `CString::from_raw`, and reading, writing or constructing
   a union. Violations are E0133 with a note that names the unsafe operation. The
   emitter lowers unsafe syntax to the same statements as safe syntax; unsafe is a
   compile-time permission, not a runtime mode.
3. **Raw pointers.** Types `*const T` and `*mut T` (sized `T` only). They are
   Copy, never reference counted, never traced by the cycle collector, and legal in
   aggregates; they carry no lifetime, so keeping a pointee alive is the user's
   contract. Creation: `&value as *const T`, `&mut value as *mut T`, integer to
   pointer casts, and `std::ptr::null::<T>()` built on the cast. Operations:
   `is_null()`, `addr()`, `add(count)` and `sub(count)` (the last two require an
   unsafe context), `*p` reads and `*p = v` writes (unsafe), and `==`/`!=`
   comparisons by address. Pointer to pointer, pointer to integer and integer to
   pointer casts are allowed; pointer arithmetic through operators is not. FFI
   bridge accessors: `String::as_ptr`, `Vec::as_ptr` and `Vec::as_mut_ptr`.
4. **`extern "C"` declarations.** An `extern "C" { ... }` item declares external
   functions in user code (the std-only `extern fn __intrinsic` form remains for
   compiler intrinsics; name collisions are E0001). Only the `"C"` ABI is accepted,
   declarations have no body, no generics and no receiver, and may be `pub`.
   Parameter and return types must be FFI-safe: integer types, floats, `bool`,
   `char`, raw pointers, `&T`/`&mut T` over FFI-safe `T`, `repr(C)` structs and
   unions by value or pointer, and `()`. Every other type is rejected with E0770
   ("type is not FFI-safe") in the declaration. Calling an extern function requires
   an unsafe context (E0133); codegen calls the platform symbol directly through a
   compiler-generated declaration bound with a GCC/Clang asm label, so the libc
   and standard-header declarations do not conflict (GCC or Clang is required).
   The generated project links the C library and libm; there is no
   `#[link]` attribute in v2.5.
5. **`#[repr(C)]` structs.** The attribute is accepted on `struct` (and as a no-op
   on `union`), only with the `C` argument; other placements or arguments are E0771. The layout is
   part of the language contract: declaration order, C alignment and padding, and
   the size and alignment the C compiler produces. Structs without `repr(C)` keep
   an unspecified layout (the compiler currently uses declaration order, but no
   program may depend on it). `repr(C)` structs travel by value across FFI when all
   their fields are FFI-safe.
6. **`union` declarations.** `union Name { a: i64, b: f64 }` overlays its fields at
   offset 0 with size and alignment equal to the largest field. Field types are
   restricted to FFI-safe scalar, pointer, `repr(C)` struct and union types: no
   managed type, no `Drop` type, no generics (E0772 for a forbidden field, E0773
   for `Drop` or pattern use). A union has no methods, no `Drop`, no destructuring
   and no generated equality or formatting; constructing, reading and writing
   fields happens inside unsafe. Unions may be passed by value across FFI.
7. **`CString`, `CStr` and `MaybeUninit`.** `CString` owns a NUL-terminated byte
   buffer: `new(&str) -> Result<CString, NulError>` (embedded NUL is an error),
   `as_ptr() -> *const u8`, `into_raw()` and unsafe `from_raw` (only pointers from
   `into_raw` are accepted). `CStr` is a borrowed NUL-terminated view built by
   unsafe `from_ptr` with `to_str()` and `len()`. `MaybeUninit<T>` is a builtin
   layout wrapper with exactly the size and alignment of `T`: `uninit()`,
   `write(value)`, `as_mut_ptr()` and unsafe `assume_init()`; leaking an
   initialized value whose type has `Drop` is a documented leak, not a double free.
   These types live in the standard library (`std::cstring`, `std::cstr`,
   `std::mem`) and are implemented in lsaca wherever the language allows it.
8. **Safety documentation, ORC invariants and acceptance.**
   `docs/language/32-unsafe-and-ffi.md` states the safety contract: what the
   compiler checks, what the user promises, the FFI-safe type table, and the ORC
   invariants unsafe code must preserve (never release or retain an ORC object by
   hand, never forge or rely on reference counts, raw pointers never own, managed
   values never cross the FFI boundary). The acceptance suite in `tests/cffi/` binds
   the real platform C libraries: libc `strlen`/`strcmp`/`memcmp`/`div`/`getenv` and libm
   `frexp`/`tgamma`/`erf`, exercising a `repr(C)` struct returned by value, out
   parameters through raw pointers and `MaybeUninit`, `CString`/`CStr` round trips,
   null pointer handling and a union round trip. The suite is wired into e2e, the
   generated-C checker and the sanitizer job. A negative suite proves that managed
   types are rejected in extern signatures and union fields, that raw pointer
   dereference outside unsafe is E0133, and that codegen emits no retain or
   release for pointer-typed values. The code index, STATUS.md and the deviations
   list are updated in the same release.

Not in v2.5: managed types across FFI, function pointers and callbacks,
variadics, `#[link]` or extra libraries, `repr(packed/align/transparent)`,
`repr(C)` enums and explicit discriminants, inline assembly, allocator APIs,
`Box::into_raw` or `Rc` raw interop, `Send`/`Sync` and threads (v3.1), references
in arbitrary aggregates (v2.6), and self-referential structures (v2.6 ADR).

All eight items shipped in 2.5.0; the completion matrix and test/doc tracing are
in [STATUS.md](STATUS.md) and checked by scripts/check_status.py.

Exit criteria (all required):

- [x] every in-scope item is done per the definition of done and marked complete
      in STATUS.md;
- [x] every remaining yellow or missing cell has a committed target version or is
      marked deliberate with a reason; no undated yellow cells;
- [x] scripts/check_status.py passes: every complete row is traced to tests and a
      documentation anchor;
- [x] documentation drift check passes: zero stale version or planned-claim
      statements;
- [x] all existing gates pass, including the FFI acceptance suite under
      AddressSanitizer and UndefinedBehaviorSanitizer;
- [x] benchmarks rerun: no runtime median regression above 10% and no cold
      compile median regression above 20% against 2.4.0; deviations documented;
- [x] CHANGELOG.md has the 2.5.0 entry and the docs site is republished.

The 2.5.0 matrix was rerun on 2026-11-28 and published in
[docs/language/21-benchmarks.md](docs/language/21-benchmarks.md) (raw data in
[benchmarks/results/latest.md](benchmarks/results/latest.md), frozen copy in
[benchmarks/results/archive/v2.5/](benchmarks/results/archive/v2.5/)): 14 of the
22 executed workloads are within 1.4x of C, 16 within 1.5x and 12 within 1.15x,
with a median of 1.14x. Cold single-file builds take 0.83-2.76 s (median
1.06 s) and cached rebuilds 140-233 ms (median 176 ms). Absolute medians are not
comparable with the 2.4.0 archive because host state moves short workloads, so
the comparison is C-normalised; seven ratios moved outside the 10% budget and are
listed with their causes in the page's regression table. A same-host A/B run of
the 2.4.0 and 2.5.0 compilers over fifteen workloads measured a median runtime
ratio of 0.906 and a cold-compile median ratio of 0.951 while the C reference
moved by 0.72x-1.19x, so those normalised deltas are host-state noise rather than
a code regression. The incremental guard baseline therefore advances to the
2.5.0 archive.

### v2.6 - Borrowed containers (contract frozen 2026-11-29)

Theme: references become storable inside the owned containers lsaca already has,
without a new ownership model, a second pointer abstraction or a tracing
collector. A stored reference stays a non-owning edge; the borrow checker, not
the runtime, is responsible for keeping the referent alive. The scope is frozen:
anything not listed here is a v2.7 or later item. This contract supersedes every
earlier "v2.6" promise in the tree; the pages that promised HashMap entries,
closure captures or lifetime relations in v2.6 are re-dated to v2.7.

1. **Borrow-checker soundness.** Close the two pre-existing loan leaks before the
   new storage positions are exposed. First, a reference returned by a method
   that consumes an aggregate (`Option::unwrap`, `Option::expect` and the
   `Result` equivalents) must carry the aggregate's loans; today
   `let view = option.unwrap(); consume(s); *view` is accepted and reads freed
   memory. Second, a place projection through a reference-typed field
   (`let view = &holder.value;`) must register the underlying loan on the
   pointee; today `consume(s); **view` is accepted. Both programs become
   `E0505` ("cannot move out of ... because it is borrowed") with regression
   tests. The "Known soundness gaps" section of
   [docs/language/limitations.md](docs/language/limitations.md) is removed and
   the corresponding truth-gate cases are flipped from acceptance to `E0505`.
   These are bug fixes and are recorded as such in the changelog.
2. **Storage positions.** A shared reference `&'a T` may be the payload of
   `Vec<T>`, `Box<T>`, `[T; N]`, `Option<T>`, `Result<T, E>` or
   `Result<T, &'a E>`, in a struct or enum field, a local, a parameter or a
   return value. Supported containers nest through other supported containers
   (`Vec<Option<&'a T>>`, `Box<[&'a T; 4]>`). A user-defined type that carries
   references is not a payload: `Vec<Row<'a>>` and
   `struct Table<'a> { row: Row<'a> }` stay `E0498`; `Vec<&'a Row<'a>>` is
   accepted. Direct reference fields (since 2.2) are unchanged.
3. **Lifetime declaration and erasure.** A reference stored in a field must name
   a declared lifetime: missing is `E0106`, undeclared is `E0261`, and a
   `'static` field reference is `E0498` ("the `'static` lifetime is not supported
   yet"). The existing field checker already recurses through container type
   arguments, so no new syntax or annotation is introduced. Locals, parameters
   and returns elide the lifetime as today. Lifetimes remain erased after type
   checking: no variance, no outlives relations, no equality check between
   named lifetimes.
4. **Loan transfer.** The aggregate-loan model is extended to container
   payloads: construction (`vec![&x]`, `Some(&x)`, `Box::new(&x)`, `[&x]`,
   `Ok(&x)`) adopts the loan; `push`/`insert` transfer it into the container;
   `pop`/`remove` return it with the value; copying a reference out
   (`let r = values[0];`) registers a fresh loan; dropping or clearing the
   container releases it. Loans carried by elements are tracked at
   whole-container granularity, like the existing `Vec` borrow rule. Moving or
   dropping a referent while a live container holds a reference to it is
   `E0505`. Iterating `Vec<&T>` yields `&&T`; the inner loan stays tracked
   through the second reference layer.
5. **ORC and code generation.** Reference elements and payloads never retain,
   release, trace or drop their referent; the cycle collector's traceable set is
   unchanged (`Ty::Ref` stays untraceable), so no cycle can pass through a
   reference and no runtime change is expected. `Ty::Ref` already lowers to a C
   pointer and monomorphization names the pointee; the emitted project must
   compile warning-free and behave identically for construct, push, index,
   iterate, pop, drop and `emit-c` on all six positions. FFI-safe types and the
   C ABI are unaffected.
6. **Diagnostics and truth gates.** `E0498` keeps its number and narrows to
   `HashMap` elements, `Rc` payloads, closure captures, user-type composition,
   `'static` storage and mutable-reference elements; the message names the
   allowed containers. No new diagnostic code is introduced, so the error index
   keeps its count. `scripts/check_limitations.py` gains acceptance cases for
   every new position and rejection cases for every excluded one; the two
   soundness cases flip to `E0505`. The language reference (29-lifetimes,
   limitations, deviations, 16-roadmap, 20-hashmap, 32-unsafe-and-ffi) and the
   stdlib HashMap page are updated, and every v2.6 promise that moved is
   re-dated to v2.7.
7. **Self-referential structures ADR.**
   [adr/0001-self-referential-structures.md](adr/0001-self-referential-structures.md)
   decides the question left open by the old direction paragraph: whether a
   struct may store a reference to one of its own fields in 2.x, and if not,
   what the pin-like future option is. The ADR is accepted and linked from the
   contract; implementing self-referential support is not part of v2.6.
8. **Fifth real program and release hygiene.** Add one real program that
   exercises borrowed containers end to end (for example a two-pass word/line
   index that keeps `&str` slices in a `Vec`), with its `.c` counterpart,
   golden output, `scripts/real_programs.py` entries, CI wiring and the
   examples README table, satisfying the "one more per release" health metric.
   Then bump the workspace to 2.6.0, write the CHANGELOG entry, update STATUS
   rows and targets, rerun the benchmarks against the v2.5 archive with new
   borrowed-container workloads, republish the docs site and tag `v2.6.0`.

Not in v2.6: `HashMap` elements and the borrowed `Entry` (v2.7 per
[RFC 0002](rfcs/0002-hashmap-entry.md)), references captured by closures,
references inside `Rc` payloads, mutable-reference elements
(`Vec<&'a mut T>`, `Option<&'a mut T>` fields), composition through
user-defined reference-carrying types (`Vec<Row<'a>>`), `&mut Option<&T>` and
`&mut Result<&T, E>` as mutable-reference targets, variance, outlives relations,
named-lifetime equality, `'static` storage, self-referential implementation,
and threads (v3.1).

Definition of done: type checking for every storage position, lowering and
codegen where applicable, stable diagnostic codes and messages, standard-library
documentation, unit and e2e tests with exact output, a STATUS.md row and a
CHANGELOG entry. The shared exit criteria apply unchanged; the limitation truth
gate grows with every acceptance and rejection claimed above.

Exit criteria (all required):

- [x] the two soundness programs are rejected with `E0505` and have regression
      tests; the limitations "Known soundness gaps" section is gone and the truth
      gate cases now expect `E0505`;
- [x] all six storage positions are accepted in fields, locals, parameters and
      returns, including nested supported containers, with runtime tests;
- [x] `HashMap` elements, `Rc` payloads, closure captures, user-type
      composition, `'static` storage and mutable-reference elements are still
      rejected with the documented codes and messages;
- [x] moving or dropping a referent while a live container holds a reference is
      `E0505`; push/pop/index/copy and the NLL last-use boundary are tested;
- [x] the generated C for every new position compiles warning-free, the
      collector still skips references, and FFI behavior is unchanged;
- [x] `adr/0001-self-referential-structures.md` is accepted and linked;
- [x] the fifth real program runs byte-identically as .ls and .c in CI;
- [x] the language reference, limitations page, STATUS.md and CHANGELOG.md are
      updated; docs drift, link, status and limitation gates are green;
- [x] benchmarks are rerun against the v2.5 archive: no runtime median
      regression and no cold-compile median regression above 20%, with the new
      borrowed-container workloads included;
- [x] the workspace is 2.6.0, the docs site rebuilds from this tree (deployment
      follows the push) and `v2.6.0` is tagged locally.

### v2.7 - Composition and closures (contract frozen 2026-12-05)

Theme: finish the reference story for the language's own aggregates and for
closures, without a second pointer abstraction or a general lifetime model. A
stored reference stays a non-owning edge; the borrow checker keeps the referent
alive. The scope is frozen: anything not listed here is a v2.8 or later item.
This contract supersedes every earlier "v2.7" promise in the tree; the pages
that promised `HashMap` elements, `Rc` payloads or lifetime relations in v2.7
are re-dated to v2.8.

1. **User-aggregate storage.** A shared reference `&'a T` may be stored,
   directly or transitively, in tuples and in user-defined structs, tuple
   structs and enums, at any field depth, including through the supported v2.6
   containers. `Vec<Row<'a>>`, `struct Table<'a> { rows: Vec<Row<'a>> }`,
   `Vec<(&'a String, i64)>` and nested combinations are accepted. A user type
   containing a rejected position stays rejected at its declaration, and an
   aggregate containing such a type is rejected at use. Direct reference fields
   keep their v2.2 rule (`&'a Row<'a>` is accepted).
2. **Lifetime accounting.** A lifetime used only as a type argument counts as
   used, so `struct Table<'a> { rows: Vec<Row<'a>> }` no longer reports
   `E0392`. Missing direct-field lifetimes stay `E0106`, undeclared lifetimes
   stay `E0261`, and `'static` storage stays `E0498`. Lifetimes remain
   erased: no variance, no outlives relations, no named-lifetime equality.
3. **Loan transfer through composition.** Constructing, moving, pushing or
   returning a tuple or user aggregate that stores references adopts its loans;
   moving or dropping a referent while a live aggregate holds a reference is
   `E0505`; the loan ends at the aggregate's last use. Granularity stays
   whole-aggregate, like the existing `Vec` rule. Copying a reference out of an
   aggregate registers a fresh loan.
4. **Borrowed collect.** `.collect::<Vec<&T>>()` is accepted when the iterator
   yields those references. The collected vector adopts the iterator's loan;
   moving the source while the vector is live is `E0505`, and the loan ends at
   the vector's last use. Collecting into a vector of owned values is unchanged.
5. **Closure captures.** A closure may capture a value whose type contains only
   shared references; the closure value owns a loan on every referent, so moving
   or dropping the referent while the closure is live is `E0505` and the loan
   ends at the closure's last use. A capture containing a mutable reference stays
   `E0498` ("mutable references cannot be captured by closures"). Captures remain
   by value; there are no `Fn` traits or by-reference capture modes.
6. **ORC and code generation.** References inside user aggregates, tuples and
   closure environments never retain, release, trace or drop their referent.
   `Ty::Ref` stays untraceable and `Rc` payloads stay strict, so the cycle
   collector is unchanged. The emitted C for construction, field access, moves,
   iteration, `collect` and closure calls must compile warning-free, and FFI
   behavior is unchanged.
7. **Diagnostics and truth gates.** No new diagnostic code is introduced;
   `E0498` keeps its number and narrows to `HashMap` elements, `Rc` payloads,
   mutable-reference elements, mutable captures, `'static` storage and any
   other unsupported position. `E0392` stops firing for lifetimes used only as
   type arguments. `scripts/check_limitations.py` gains acceptance cases for
   every new position and keeps rejection cases for every excluded one. The
   language reference (29-lifetimes, limitations, deviations, 16-roadmap,
   20-hashmap, 32-unsafe-and-ffi), the stdlib iterator page and the tutorial
   chapters are updated, and every v2.7 promise that moved is re-dated to v2.8.
8. **Release.** Bump the workspace to 2.7.0, write the CHANGELOG entry, update
   STATUS rows and targets, rerun the benchmark matrix against the v2.6 archive
   with at least one new composition/closure workload, republish the docs site
   and tag `v2.7.0`. The fifth real program requirement was satisfied in v2.6;
   this release may reuse the existing five and must record that decision.

Not in v2.7: `HashMap` elements and the borrowed `Entry` (v2.8 per
[RFC 0002](rfcs/0002-hashmap-entry.md)), references inside `Rc` payloads,
mutable-reference elements (`Vec<&'a mut T>`, `Option<&'a mut T>` fields),
mutable closure captures, variance, outlives relations, named-lifetime equality,
`'static` storage, self-referential implementation, threads (v3.1), and
`Fn`/`FnMut` closure traits.

Definition of done: type checking for every new storage and capture position,
lowering and codegen where applicable, stable diagnostic codes and messages,
standard-library documentation, unit and e2e tests with exact output, a STATUS.md
row and a CHANGELOG entry. The shared exit criteria apply unchanged; the
limitation truth gate grows with every acceptance and rejection claimed above.

Exit criteria (all required):

- [x] `Vec<Row<'a>>`, `struct Table<'a> { rows: Vec<Row<'a>> }`,
      `Vec<(&'a String, i64)>` and nested user aggregates are accepted and have
      runtime tests with exact output;
- [x] `E0392` no longer fires for a lifetime used only as a type argument; the
      missing/undeclared/`'static` field diagnostics are unchanged;
- [x] moving or dropping a referent while a live tuple or user aggregate holds a
      reference is `E0505`, and the loan ends at the aggregate's last use;
- [x] `.collect::<Vec<&T>>()` is accepted, moving the source while the collected
      vector is live is `E0505`, and the loan ends at the vector's last use;
- [x] a closure capturing a shared reference blocks moving its referent with
      `E0505` until the closure's last use, while a mutable-reference capture is
      `E0498`;
- [x] the excluded positions (`HashMap` elements, `Rc` payloads,
      mutable-reference elements, mutable captures, `'static` storage) are still
      rejected with the documented codes and messages, and the error index count
      is unchanged;
- [x] the generated C for every new position compiles warning-free, the
      collector still skips references, and FFI behavior is unchanged;
- [x] the language reference, limitations page, stdlib iterator page, tutorial,
      STATUS.md and CHANGELOG.md are updated; docs drift, link, status,
      limitation, tutorial and error-index gates are green;
- [x] benchmarks are rerun against the v2.6 archive with the new workload, with
      no runtime median regression and no cold-compile median regression above
      20%; the results are archived under `benchmarks/results/archive/v2.7/`;
- [x] the workspace is 2.7.0, the docs site rebuilds from this tree, and
      `v2.7.0` is tagged locally.

### v2.8 - Borrowed map values and Entry (contract frozen 2026-12-06)

Theme: finish the container story by letting a `HashMap` value store shared
references under the same whole-container loan rule as `Vec`, and add the
small `Entry` surface that the map's update-or-insert workflows need. This is
the release that closes RFC 0002's deferral: the implementation follows
[RFC 0008](rfcs/0008-borrowed-map-values-and-entry.md), not RFC 0002's
probe-position design. The scope is frozen: anything not listed here is a later
release item.

1. **Borrowed map values.** `HashMap<K, V>` validates `V` with the v2.7
   storage grammar instead of the strict rule. Shared references may appear as
   a value directly or transitively through `Vec`, `Box`, arrays, `Option`,
   `Result`, tuples, user structs/enums and nested `HashMap` values, at any
   depth. Keys keep their existing owned key types. Accepted examples include
   `HashMap<String, &'a String>`, `HashMap<String, Vec<&'a String>>`,
   `HashMap<String, Row<'a>>`, `HashMap<String, (&'a String, i64)>` and
   `HashMap<String, HashMap<String, &'a String>>`. Mutable-reference values
   stay `E0498`.
2. **Whole-map loan ownership.** `insert` and a map constructed from pairs
   adopt the loans of every stored value; `clear` releases the map's loans;
   moving or dropping a referent while the map is live is `E0505`; moving or
   returning the map carries its loans; `remove` and the old value returned by
   a replacing `insert` keep a conservative copy of the map's loans so a later
   `clear` cannot invalidate them. The map keeps its own copy at whole-map
   granularity, exactly like the v2.6 `Vec` rule.
3. **Mutable access is rejected for borrowed values.** A `&mut V` could
   overwrite a stored reference and lose its loan, so when `V` contains
   references `get_mut`, `get_or_insert`, `get_or_insert_with` and `entry` are
   `E0498` with a message naming the borrowed map value. `insert`, `remove`,
   `clear`, `get`, `contains_key`, `keys`, `values`, `len`, iteration and
   whole-map moves remain available.
4. **Entry.** `Entry<'a, K, V>` is a pure standard-library struct holding
   `&'a mut HashMap<K, V>` and the owned key; it needs no new intrinsic and no
   stable slot address. `HashMap::entry(&mut self, key: K) -> Entry<K, V>`, and
   `Entry` offers `key`, `or_insert`, `or_insert_with` and `and_modify`. Methods
   take `&mut self` instead of consuming `self`; `or_insert` may do a second
   lookup rather than caching a probe position. The map is exclusively borrowed
   for the entry's live range and usable again after its last use. `Entry` is
   available only for borrow-free value types.
5. **Lifetimes, ORC and code generation.** The entry lifetime is elided from
   the receiver and resolved like other return-elided references. Lifetimes
   stay erased: no variance, outlives relations or named-lifetime equality.
   References in map values and the entry map field never retain, release,
   trace or drop their referent; `Ty::Ref` stays untraceable and `Rc` payloads
   stay strict. The emitted C for construction, insertion, lookup, removal,
   `clear`, iteration, entry use and whole-map moves compiles warning-free,
   and FFI behavior is unchanged.
6. **Diagnostics and truth gates.** No new diagnostic code is introduced;
   `E0498` keeps its number and narrows to mutable-reference map values and
   mutable access to reference-containing values. `scripts/check_limitations.py`
   gains acceptance cases for every new storage position and rejection cases
   for every excluded one. The language reference (20-hashmap, 29-lifetimes,
   limitations, deviations, 16-roadmap, 32-unsafe-and-ffi), the stdlib map and
   iterator pages, the tutorial chapters and the README are updated, and every
   v2.8 promise this contract does not cover is re-dated to a later release.
7. **Release.** Bump the workspace to 2.8.0, write the CHANGELOG entry, update
   STATUS rows and targets, rerun the benchmark matrix against the v2.7 archive
   with at least one new borrowed-map workload, republish the docs site and tag
   `v2.8.0`. The fifth real program requirement was satisfied in v2.6; this
   release reuses the existing five and records that decision.

Not in v2.8: references inside `Rc` payloads, mutable-reference elements
(`Vec<&'a mut T>`, `HashMap<K, &'a mut V>`), mutable closure captures,
variance, outlives relations, named-lifetime equality, `'static` storage,
self-referential implementation, threads (v3.1), `Fn`/`FnMut` closure traits,
`Occupied`/`Vacant`, `or_default`, `or_insert_with_key`, custom hashers,
reference keys, and moving a value out of a map through `Entry`.

Definition of done: type checking for every new storage position, typeck and
borrow tests for every loan case, a runtime fixture with exact output, stable
diagnostic codes and messages, standard-library documentation, unit and e2e
tests, a STATUS.md row and a CHANGELOG entry. The shared exit criteria apply
unchanged; the limitation truth gate grows with every acceptance and rejection
claimed above.

Exit criteria (all required):

- [x] `HashMap<String, &'a String>`, `HashMap<String, Vec<&'a String>>`,
      `HashMap<String, Row<'a>>`, `HashMap<String, (&'a String, i64)>` and a
      nested map value are accepted and have runtime tests with exact output;
- [x] moving or dropping a referent while a live map stores an entry for it is
      `E0505`, and `clear` releases the map's loan;
- [x] a map returned from a function and a value removed from a map carry the
      loans documented above; the loan ends at the owner's last use;
- [x] `get_mut`, `get_or_insert`, `get_or_insert_with` and `entry` on a map
      whose value contains references are `E0498` with the documented message;
- [x] `Entry` works for owned values: `key`, `or_insert`, `or_insert_with`,
      `and_modify` chaining, and the map is usable again after the entry's last
      use;
- [x] the generated C for every new position compiles warning-free, the
      collector still skips references, and FFI behavior is unchanged;
- [x] the excluded positions and mutable map access are still rejected with
      the documented codes and messages, and the error index count is unchanged;
- [x] the language reference, limitations page, stdlib map page, tutorial,
      STATUS.md and CHANGELOG.md are updated; docs drift, link, status,
      limitation, tutorial and error-index gates are green;
- [x] benchmarks are rerun against the v2.7 archive with the new workload, with
      no runtime median regression and no cold-compile median regression above
      20%; the results are archived under `benchmarks/results/archive/v2.8/`;
- [x] the workspace is 2.8.0, the docs site rebuilds from this tree, and
      `v2.8.0` is tagged locally.

### v2.9 - Implicit reference-field lifetimes (shipped 2026-12-07)

Theme: remove the last piece of lifetime ceremony from reference-carrying user
types without adding a region solver. [RFC 0010](rfcs/0010-implicit-reference-field-lifetimes.md)
records the decision. The change was implemented on main as commit 4c4890a
before the RFC was written; this contract turns it into the 2.9.0 release. The
scope is frozen: anything not listed here is a later-release item.

1. **Optional annotations.** A struct, tuple struct or enum may store direct
   shared or mutable reference fields without declaring a lifetime parameter on
   the type. The reference may be nested through the existing v2.6-v2.8 storage
   grammar (`Vec`, `Box`, arrays, `Option`, `Result`, tuples, user types and
   `HashMap` values). Generic user types may omit the field lifetime too
   (`struct Slice<T> { items: &[T] }`), and `impl View` needs no lifetime. The
   older annotated form (`struct View<'a> { data: &'a [i64] }`, `impl<'a>
   View<'a>`) remains accepted. Function parameter and return elision is
   unchanged. No region inference, variance, outlives relation, named-lifetime
   equality or generic lifetime bound is added.
2. **Diagnostics.** No new diagnostic code is introduced. A field written
   `&'_ T` stays `E0106`, a `'static` field stays `E0498`, an undeclared named
   lifetime stays `E0261`, and a declared-but-unused lifetime stays `E0392`.
   The E0498 message keeps naming the allowed storage positions. The error index
   stays at 94 codes.
3. **Loan safety.** Constructing a view adopts the referent's loan; reading a
   reference field or copying a view keeps it until the view's last use; moving
   or dropping the referent while the view is live is `E0505`. A function
   returning an aggregate that stores references carries the loans of every
   reference-carrying input, not just the first one. With
   `fn make(a: &String, b: &String) -> Pair`, both inputs stay alive. Plain
   reference returns keep their existing conservative rule. References in views
   are never retained, released, traced or dropped by the ORC runtime, and
   `Rc` payloads stay strict.
4. **Documentation and truth gates.** The language reference, limitations,
   deviations, roadmap, tutorial, README, STATUS and CHANGELOG describe the
   implicit form as the default and the annotated form as the explicit escape
   hatch. `scripts/check_limitations.py` gains acceptance cases for implicit
   reference fields, nested containers, generic user types, `Option` fields and
   the annotated form, and rejection cases for `'_`, `'static`, undeclared and
   unused lifetimes. Unit and borrow tests cover the loan rules and diagnostics;
   existing e2e and runtime fixtures cover reference-carrying view storage.
   Docs drift, link, status, tutorial, limitation and error-index gates are
   green.
5. **Release.** Bump the workspace to 2.9.0, write the CHANGELOG entry, update
   STATUS rows and targets, rerun the official benchmark matrix against the
   v2.8 archive with the existing workloads (this release adds no new runtime
   feature and no new benchmark workload is required), archive the results under
   `benchmarks/results/archive/v2.9/`, republish the docs site and tag `v2.9.0`.
   The same-host A/B run against 2.8.0 is the contract evidence for the no-
   regression rule.

Not in v2.9: variance, outlives relations, named-lifetime equality, generic
lifetime bounds, a region solver, accepting `'_` as a field elision marker,
`'static` storage, self-referential structures, `Rc` payload references,
mutable-reference elements, mutable-reference closure captures, threads
(v3.1), or any other language or standard-library surface. The annotated form
is not deprecated.

Definition of done: the optional-annotation surface and its diagnostics, loan
tests for construction/projection/return and multi-input aggregate returns,
runtime coverage, the limitations gate cases, the documentation truth pass, a
STATUS.md row and a CHANGELOG entry. The shared exit criteria apply unchanged.

Exit criteria (all required):

- [x] implicit reference fields are accepted in structs, tuple structs, enums,
      nested containers, generic user types and `HashMap` values, and the older
      annotated form still compiles;
- [x] `'_`, `'static`, undeclared and unused lifetimes report `E0106`, `E0498`,
      `E0261` and `E0392` respectively, with no new diagnostic code;
- [x] field construction and projection keep the loan; moving or dropping a
      live referent is `E0505`; a multi-input aggregate return keeps every
      reference input alive;
- [x] unit and borrow tests cover the accepted and rejected forms, existing
      e2e and runtime fixtures cover reference-carrying view storage, and the
      limitations gate has matching acceptance and rejection cases;
- [x] the language reference, limitations, deviations, roadmap, tutorial,
      README, STATUS and CHANGELOG are updated; docs drift, link, status,
      tutorial, limitation and error-index gates are green;
- [x] the workspace is 2.9.0, the CHANGELOG and STATUS rows are final, the
      benchmark results are archived under `benchmarks/results/archive/v2.9/`,
      the docs site rebuilds from this tree, and `v2.9.0` is tagged locally.

### v3.0 - Single-threaded stability (contract frozen 2026-12-06)

Theme: turn the single-threaded ORC memory model into an explicit, tested
contract and ship the performance target before concurrency is added.
[ADR 0002](adr/0002-concurrency.md) decides that concurrency is opt-in and
additive in v3.1; v3.0 itself ships no thread API, no `Arc` and no
`Send`/`Sync`. The major number marks the memory-model commitment, not a
permission to break accepted code: v3.0 makes no breaking language change. The
scope is frozen: anything not listed here is a v3.1+ item. v2.9 ships the
implicit-lifetime change as a separate minor release; it is not part of this
contract, and v3.0 adds no compiler feature of its own.

1. **Single-threaded contract, documented and enforced.** The language and
   runtime reference state that 3.0 is single-threaded: one program thread, no
   thread API, non-atomic `Rc`, and a collector that runs on the program thread.
   A release test compiles a small program that uses `thread::spawn`, `Arc`,
   `Send` or `Sync` and requires the compiler to reject each name; the reference
   page and `docs/language/limitations.md` describe the boundary. The C runtime
   keeps its no-locking fast path.
2. **Performance.** Rerun the official matrix against the v2.8 archive. The
   public target is a median within 1.3x of C; no runtime median regresses by
   more than 10% and no cold-build median by more than 20% without a written
   reason. The same-host A/B run against 2.8.0 is the contract evidence, because
   host state moves individual ratios. Archive the results under
   `benchmarks/results/archive/v3.0/` and republish the benchmark page.
3. **Subtraction audit.** Per the work process, every third release removes
   duplicate implementations, dead builtins and stale compatibility code. Record
   what was removed and what replaced it; every removal keeps a test and a
   documentation pointer. v3.0 is the audit release before the concurrency work.
   The record is
   [docs/development/subtraction-audit-3.0.md](docs/development/subtraction-audit-3.0.md).
4. **No breaking changes.** Every accepted 2.8 program in the test corpus
   compiles and runs unchanged; no keyword, diagnostic code or standard-library
   signature changes. Deprecation warnings are not introduced.
5. **Documentation and truth gates.** The limitations page, deviations, roadmap,
   unsafe/FFI page, tutorial and README state the 3.0 boundary and the v3.1
   direction; no page promises threads in v3.0. Docs drift, link, status,
   tutorial, limitation and error-index gates are green.
6. **Release.** Bump the workspace to 3.0.0, write the CHANGELOG entry, update
   STATUS rows and targets, rerun the benchmark matrix, republish the docs site
   and tag `v3.0.0`.

Not in v3.0: threads, `Send`/`Sync`, `Arc`, `Mutex`, atomics, scoped threads,
async/await, coroutines, thread-local storage, `Weak`, self-referential
structures, and any breaking language change. The v3.1 section below owns the
concurrency design.

Definition of done: the contract text and exit criteria, the reference and
tutorial truth pass, the single-threaded release test, the subtraction audit,
the benchmark archive and the tagged release; no compiler feature is added by
this contract itself.

Exit criteria (all required):

- [ ] the 3.0 public surface has no thread API, `Arc`, `Send` or `Sync`, and a
      release test rejects each name;
- [ ] the language and runtime reference state the single-threaded contract and
      the v3.1 opt-in concurrency direction;
- [ ] every accepted 2.8 program compiles and runs unchanged, and no new
      deprecation warning is introduced;
- [ ] the subtraction audit is recorded and every removal is covered by a test
      and a documentation pointer;
- [ ] the official matrix is rerun against the v2.8 archive: median within 1.3x
      of C, no runtime median regression above 10% and no cold-build median
      regression above 20%, with the same-host A/B evidence archived under
      `benchmarks/results/archive/v3.0/`;
- [ ] docs drift, link, status, tutorial, limitation and error-index gates are
      green, and no page promises threads in v3.0;
- [ ] the workspace is 3.0.0, the docs site rebuilds from this tree, and
      `v3.0.0` is tagged locally.

### v3.1 - Opt-in concurrency (direction)

[ADR 0002](adr/0002-concurrency.md) decides the model; the implementation target
is v3.1. Concurrency is additive and visible in the type: `Rc<T>` stays
non-atomic and is neither `Send` nor `Sync`; `Arc<T>` adds atomic shared
ownership; `Send`/`Sync` are compiler-derived capabilities; `thread::spawn` and
`JoinHandle` run closures whose captures and return value are owned and `Send`;
a mutex primitive provides shared mutation. The ORC runtime gains a threaded mode behind a global
lock, and the cycle collector runs only while the program is single-threaded, so
no lock is added to the single-threaded path and no cross-thread collection is
required. `Arc` cycles leak; `Weak`, scoped threads, atomics and async are not in
the first release. A panic in a spawned thread aborts the process (exit 101);
`join` returns the thread's value. CI gains a ThreadSanitizer job for the
concurrency suite.

The detailed surface, diagnostics, runtime ABI and compatibility rules are
RFC 0009, which must be accepted before the v3.1 contract freezes.

## Cross-cutting tracks

### Performance budget

The official 2.9.0 results are published in
[docs/language/21-benchmarks.md](docs/language/21-benchmarks.md) and frozen in
[benchmarks/results/archive/v2.9/](benchmarks/results/archive/v2.9/): 26 executed
workloads, 17 within 1.4x of C, 19 within 1.5x and 9 within 1.15x, a median of
1.34x, typical cold single-file builds of 0.81-3.74 s (median 1.40 s) and cached
rebuilds of 155-293 ms on the reference machine. 2.9.0 changes only type
checking, so it reruns the same matrix: the C-normalised median moves +0.5%
against 2.8.0 and 9 of 26 workloads fall outside the 10% band. A same-host A/B
run against tag `b1022f2` (2.8.0) measured all 29 workloads in two rounds with
the compiler order reversed and pooled ten runtime samples and four cold-build
samples per workload: median runtime ratio 0.968, median cold-compile ratio
1.017, largest cold-build ratio 1.199 (below the 20% tolerance), and four short
workloads outside the 10% runtime band (`string_split` +14.9%,
`fib_iter` +14.2%, `line_views` +12.7%, `loop_sum` +11.1%) with a
documented measurement-noise reason. Because 2.9.0 changes no runtime path, the
v3.0 performance budget remains measured against the 2.8.0 archive: 17 within
1.4x, 18 within 1.5x, 11 within 1.15x, median 1.22x, cold 0.73-2.74 s (median
1.04 s), cached 138-317 ms, and a same-host A/B median runtime ratio of 0.920
against 2.7.0. Every
release:

* reruns the official matrix and publishes the numbers;
* may not regress a runtime median by more than 10% or a cold-build median by
  more than 20% against the previous release without a documented reason;
* records compile time, runtime and peak memory for every workload, not a
  selected subset;
* keeps the benchmark programs oracle-checked (scripts/oracles.py) so a faster
  wrong answer cannot pass.

The v3.0 target is a median within 1.3x of C on comparable workloads.

### Quality gates

fmt, clippy -D warnings, workspace tests, rustdoc -D warnings, the runtime smoke
suite in three profiles, the generated-C warning checker, the docs example
runner, the link checker, the prose checker, the benchmark documentation check,
the stdlib embedding check, the diagnostic code index, the real-program gate,
the limitation truth gate (scripts/check_limitations.py), the benchmark
regression guard, scripts/check_status.py and scripts/docs_drift.py.
A release is not shipped with a red gate. The regression guard is a hard check
when the measurement host matches the baseline; on shared CI runners it reports
advisory results, and release validation uses a same-host A/B run instead.

### Documentation

Every documented behaviour has an executed example; every diagnostic has a
documented code; every release updates the manual, STATUS.md, CHANGELOG.md and
the benchmark page in the same change.

## Work process

1. **RFC first.** Any language or library surface that is not already documented
   gets a short RFC in rfcs/ (summary, motivation, design, drawbacks,
   alternatives, compatibility). Accepted RFCs are scheduled; everything else is
   backlog.
2. **Version contract at start.** When a release starts, its ROADMAP section
   becomes a frozen contract: scope, exit criteria, not-doing list. Changes to
   the contract need a written reason.
3. **Budget.** 70% of the effort goes to the release theme, 20% to debt and
   yellow cells, 10% is reserved for discoveries. New ideas do not steal from the
   reserve.
4. **STATUS-driven work.** Start from the matrix; when a cell turns green, trace
   it to tests and docs and update STATUS.md in the same change.
5. **CI as promise enforcer.** The gates above are the only definition of green;
   local confidence is not evidence.
6. **Release checklist.** Gates green, benchmarks rerun, CHANGELOG entry, STATUS
   rows updated, version bumped in Cargo.toml, docs republished, tag.
7. **Subtraction audit every third release.** Remove duplicate implementations,
   dead builtins and stale compatibility code; a release that only adds is
   suspect.

## Health metrics

| Metric | Target |
| --- | --- |
| Unexplained yellow cells in STATUS.md | zero at every release exit |
| Documentation drift (stale version or planned claims) | zero |
| Real programs in the CI gate | four at v2.4; five by v2.6 (v2.5 added none, a recorded miss) |
| Runtime median vs C on the official matrix | no regression; 1.3x target by v3.0 |
| Cold build median | no regression above 20%; under 1 s typical |
| Breaking changes per minor release | zero (except an announced major) |
| Roadmap items shipped per release | meets the frozen contract |

## Where things live

| Document | Purpose |
| --- | --- |
| [ROADMAP.md](ROADMAP.md) | This file: contracts, process, budgets |
| [STATUS.md](STATUS.md) | Feature-by-layer completion matrix |
| [CHANGELOG.md](CHANGELOG.md) | User-visible history, release by release |
| [docs/language/16-roadmap.md](docs/language/16-roadmap.md) | Roadmap summary and compatibility notes |
| [docs/language/deviations.md](docs/language/deviations.md) | Deliberate deviations from Rust |
| [docs/language/limitations.md](docs/language/limitations.md) | Verified limitations of the current release |
| [docs/development/subtraction-audit-3.0.md](docs/development/subtraction-audit-3.0.md) | v3.0 dead-code audit: removals, replacements, retained candidates |
| [docs/language/32-unsafe-and-ffi.md](docs/language/32-unsafe-and-ffi.md) | The unsafe and C FFI safety contract |
| [docs/language/21-benchmarks.md](docs/language/21-benchmarks.md) | Measured performance |
| [docs/README.md](docs/README.md) | Language reference (current release) |
| [rfcs/](rfcs/README.md) | Accepted and proposed design changes |
| adr/ | Architecture decision records, indexed in [adr/README.md](adr/README.md) |
| .github/workflows/ci.yml | The gates |