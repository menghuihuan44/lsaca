# Roadmap

lsaca borrows Rust's surface syntax and some of its semantics, but it is a
smaller language with an explicitly different memory model. This page records
what is planned next and the compatibility story. The detailed reference lives
on two companion pages: deliberate design differences are catalogued in
[Deviations from Rust](deviations.md), and verified gaps are listed in
[Known limitations](limitations.md).

The forward-looking plan, the completion matrix and the release history live at
the repository root: [ROADMAP.md](../../ROADMAP.md) is the contract,
[STATUS.md](../../STATUS.md) records what is complete, layer by layer, and
[CHANGELOG.md](../../CHANGELOG.md) is the user-visible history.

Version-by-version history — what each release added — lives in
[CHANGELOG.md](../../CHANGELOG.md); the plan is in [ROADMAP.md](../../ROADMAP.md)
and the completion matrix in [STATUS.md](../../STATUS.md).

## Next releases

v2.9.0 shipped on 2026-12-07 and was deliberately small. It made
reference-field lifetime annotations optional on user-defined types
([RFC 0010](../../rfcs/0010-implicit-reference-field-lifetimes.md)): neither the
type nor its fields have to spell a lifetime, and the annotated form remains
accepted. No region inference, variance, outlives relation or named-lifetime
equality is added, and accepted 2.8 programs keep compiling. The scope and exit
criteria are frozen in [ROADMAP.md](../../ROADMAP.md).

v3.0.0 shipped on 2026-12-07 as the single-threaded stability release. It
adds no language surface and no breaking change: 3.0 is specified as a
single-threaded language, the release test
`crates/lsaca/tests/v30_contract.rs` rejects `std::thread` and `thread::spawn`,
`Arc`, `Mutex`, atomics and `Send`/`Sync` in type position, and the dead-code
audit is recorded in
[docs/development/subtraction-audit-3.0.md](../development/subtraction-audit-3.0.md).
The release targets an official median within 1.3x of C and was validated by a
same-host A/B run against 2.8.0; the exact scope and exit criteria are frozen in
[ROADMAP.md](../../ROADMAP.md).

v3.1 is next: [ADR 0002](../../adr/0002-concurrency.md) decides that concurrency
arrives as an opt-in, additive feature. `Rc<T>` stays non-atomic and neither
`Send` nor `Sync`; `Arc<T>`, compiler-derived `Send`/`Sync` capabilities,
`thread::spawn` and a mutex are planned for that release. RFC 0009 freezes the
surface and the runtime ABI before v3.1 starts.

## Compatibility

lsaca 3.0.0 is a stability release with no language change: accepted 2.9.0
programs keep compiling and behaving the same way. The compatibility notes for
2.9 and earlier follow.

The 2.4 release added array/slice/`@` patterns, break values, `pub(super)`/`pub(in path)` and
module aliases, collection entry idioms and constructors, the `min`/`max`
iterator terminals, `process::Command`, UDP sockets and crate-wide formatting.
The 2.4-specific changes are:

* **New syntax and typing.** Fixed-size array patterns, slice patterns with at
  most one `..`, and `name @ pattern` bindings work in every pattern position.
  A `loop` expression takes the type of its break values; a value in a
  `while`/`for` break is `E0571`, and a value on `continue` is `E0308`.
  `pub(super)` and `pub(in path)` are accepted, and a `use … as …` alias may
  name a module as well as an item.
* **New library surface.** `HashMap::get_or_insert` and
  `get_or_insert_with` (the borrowed `Entry` arrived later in 2.8.0 per
  [RFC 0008](../../rfcs/0008-borrowed-map-values-and-entry.md)), constructors and accessors on
  `HashSet`, `BTreeSet`, `BTreeMap`, `VecDeque` and `BinaryHeap`, the
  `min`/`max` iterator terminals, `process::Command`, and
  `net::SocketAddr`/`UdpSocket`. The additions are additive; no C ABI breaks.
* **Formatter package mode.** `lsaca fmt [PATH] [--check]` accepts a file or a
  directory, discovers the nearest `lsaca.toml` for a directory, validates every
  module before writing, and lists unformatted files from `--check`. `--stdout`
  remains single-file only.
* **Protocol boundaries.** [RFC 0003](../../rfcs/0003-derive-and-protocols.md)
  keeps protocols compiler-defined in 2.x: no derive attributes, operator
  overloading or user `Display`/`Debug`/`Default`/`Ord`/`Hash` impls.
  [RFC 0004](../../rfcs/0004-concurrency.md) records that 2.x is single-threaded
  by contract; [ADR 0002](../../adr/0002-concurrency.md) decides that v3.0 keeps
  that contract and v3.1 adds opt-in concurrency. UFCS stays `E0599`
  (deviation 19).

The 2.5 release adds controlled unsafety and C FFI. It is additive for
accepted code except for two new keywords: `unsafe` and `union` can no longer be
used as identifiers, so a program that named a variable, function or type
`unsafe` or `union` must rename it; the parser reports this as a syntax error.
The language is pre-1.0, so there is no deprecation window. The 2.5 additions
are:

* **New syntax.** `unsafe { … }` blocks, `unsafe fn`, raw pointer types
  `*const T`/`*mut T`, pointer casts, `extern "C" { … }` blocks,
  `#[repr(C)]` on a struct and `union` declarations with C layout.
* **New library surface.** `std::ptr` (`null`, `null_mut`, `is_null`, `addr`,
  unsafe `add`/`sub`), `std::cstring` (`CString`), `std::cstr` (`CStr`) and
  `std::mem` (`MaybeUninit<T>`); `String::as_ptr` and `Vec::as_ptr`/
  `as_mut_ptr` expose their buffers to C.
* **A new permission boundary.** Reading or writing through a raw pointer,
  calling an `extern "C"` function, `assume_init`, `CStr::from_ptr`,
  `CString::from_raw` and union access require an unsafe context (`E0133`).
  Only the C ABI is supported; there are no function pointers, callbacks,
  variadics or `#[link]`.
* **Safety contract and ORC invariants.** Managed values never cross the FFI
  boundary, raw pointers never own and counts are never manipulated by hand.
  The full contract and the FFI-safe type table are in
  [Unsafe code and C FFI](32-unsafe-and-ffi.md); the design rationale is in
  [RFC 0005](../../rfcs/0005-controlled-unsafe-and-ffi.md).

The 2.6 release adds borrowed containers. It is additive for accepted code: a
shared reference may now be stored in `Vec<T>`, `Box<T>`, a fixed-size array
`[T; N]`, `Option<T>` and `Result<T, E>`, nested in any combination, as a struct
or enum field, a local, a parameter or a return value. In 2.6 a reference
field still had to name a declared lifetime (`E0106`/`E0261`); since
2.9.0 the annotation is optional and the older form stays accepted,
while a `'static` field remains unsupported (`E0498`). The borrow checker tracks a stored reference at
whole-container granularity until the container's last use, so moving or
dropping the referent while the container — or a view copied out of it, or a
temporary `unwrap`/`expect` of a returned container — is live is `E0505`.
`Option::unwrap`/`expect` and the `Result` equivalents transfer the loan, and a
projection through a reference-typed field keeps it. Iterating a `Vec<&T>` works
and tracks the inner loan.

Still rejected with `E0498` in 2.6: `HashMap` elements, `Rc` payloads, tuple
payloads, closure captures, mutable-reference elements (`Vec<&'a mut T>`) and
user-defined types that themselves carry references (`Vec<Row<'a>>`). Collecting
references into a `Vec` was a current limitation. Composition, borrowed
`collect` and closure captures were delivered in 2.7 (below); lifetime variance,
`outlives`, named-lifetime equality, generic lifetime bounds and borrowed
`HashMap` entries were deferred at the time, and the borrowed map entries
arrived in 2.8.0 (below).

The 2.7 release adds composition and closures. It is additive for accepted code:
a shared reference may now be stored in tuples and user-defined structs, tuple
structs and enums, directly or transitively through the 2.6 containers
(`Vec<Row<'a>>`, `Vec<(&'a String, i64)>` and deeper nestings are accepted), and a
closure may capture a value whose type contains only shared references. A
lifetime used only as a type argument counts as used, so
`struct Table<'a> { rows: Vec<Row<'a>> }` no longer reports `E0392`; missing
direct-field lifetimes stay `E0106`, undeclared lifetimes `E0261` and `'static`
storage `E0498`. The borrow checker adopts the loans of a constructed, moved,
pushed or returned tuple, user aggregate or closure; moving or dropping a live
referent is `E0505`, and the loan ends at the owning aggregate's or closure's
last use.
`.collect::<Vec<&T>>()` is accepted and adopts the iterator's loan.
`HashMap` elements, `Rc` payloads, mutable-reference elements and
mutable-reference closure captures stayed `E0498` at that release; captures
remain by value, with no `Fn`/`FnMut` traits. Variance, `outlives`, named-lifetime
equality, generic lifetime bounds and borrowed `HashMap` entries were deferred at
the time (see [ROADMAP.md](../../ROADMAP.md) and
[RFC 0007](../../rfcs/0007-references-in-user-storage-and-closures.md)).

The 2.8 release adds borrowed map values and the Entry API. It is additive for
accepted code: a shared reference may now be stored as a `HashMap` value through
the 2.6/2.7 storage grammar, so `HashMap<String, &'a String>`,
`HashMap<String, Vec<&'a String>>`, `HashMap<String, Row<'a>>`,
`HashMap<String, (&'a String, i64)>` and nested maps are accepted. Keys remain
owned. The map's loan is tracked at whole-map granularity: `insert` and
`HashMap::from` adopt the loans, `clear` releases them, `get`, `values` and
iteration keep them, and `remove` or a replaced value keeps them conservatively;
moving or dropping the referent while the map is live is `E0505`.
`HashMap::entry` returns the stdlib `Entry<'a, K, V>` with `key`,
`or_insert`, `or_insert_with` and `and_modify`; the methods take `&mut self`,
so the entry is bound to a local, and `and_modify(...).or_insert(...)` chains.
A map whose value type stores references is shared-access only: `get_mut`,
`get_or_insert`, `get_or_insert_with` and `entry` are `E0498`, while `get`,
`insert`, `remove`, `clear`, `contains_key`, `keys`, `values` and iteration
work. `Rc` payloads, mutable-reference values, mutable-reference closure
captures and `'static` fields remain `E0498`. Reference keys, custom hashers,
`Occupied`/`Vacant`, `or_default` and moving a value out through an entry remain
later work; lifetime variance, `outlives`, named-lifetime equality and generic
lifetime bounds remain deferred (see
[RFC 0008](../../rfcs/0008-borrowed-map-values-and-entry.md)).

The 2.9.0 release makes reference-field lifetime annotations optional.
A struct, tuple struct or enum may write `struct View { data: &[i64] }`; the
older `struct View<'a> { data: &'a [i64] }` and `impl<'a> View<'a>` remain
accepted. The implicit form is accepted for direct fields, nested containers,
generic user types and `HashMap` values, while `&'_ T` stays `E0106`, `'static`
stays `E0498`, an undeclared lifetime stays `E0261` and a declared-but-unused
lifetime stays `E0392`. Loan tracking is unchanged: the view keeps the referent
alive until its last use, and an aggregate returned from a function keeps every
reference-carrying input alive. No region solver, variance, outlives relation
or named-lifetime equality is added; see
[RFC 0010](../../rfcs/0010-implicit-reference-field-lifetimes.md).

The 2.2 changes remain when upgrading from 2.1 or earlier:

* **New syntax.** Array types `[T; N]` and literals, array repeat literals
  `[value; N]`, loop labels `'outer: …` with `break 'outer`/`continue 'outer`,
  lifetime parameters (`struct View<'a>`, `impl<'a>`) and reference fields are
  accepted; previously these were parse errors.
* **New library surface.** `From`, `Error::source`, `Vec::get_mut`/
  `first_mut`/`last_mut`, slice `get_mut` and `HashMap::get`/`get_mut` (taking
  `&K` — call with `&key`); `get` on a map now borrows its key and returns
  `Option<&V>`, while `get_with` and `values()` keep cloning.
* **New command.** `lsaca fmt <FILE.ls>` with `--check` and `--stdout`.

The 2.3 release added borrowed iteration, I/O streams, `PathBuf`/`Path`, Unicode
character classification and partial moves; it introduced no incompatible
language change.

The 2.1 incompatibilities remain when upgrading from 2.0 or earlier:

* **Integer literals default to `i32`.** Code that let an unsuffixed literal or
  a `0` initializer infer `i64` needs a suffix (`1i64`, `1_000_000_000i64`) or an
  annotation, and an accumulator such as `let mut total = 0;` now counts in
  `i32`.
* **Lengths, indices and counts are `usize`.** `len()`, indexing, `find()`
  offsets, `count()`, `enumerate()`, the `with_capacity` argument and the
  truncation and swap arguments are `usize`; combine them with arithmetic
  values through `as`.
* **Text parameters take `&str`.** Standard-library methods that used to take a
  `String` (`contains`, `starts_with`, `ends_with`, `find`, `split`,
  `split_whitespace`, `trim_start`, `trim_end`, `replace`, `push_str`, …) now take
  `&str`: pass a literal directly or `&owned` for a `String` variable. A string
  literal in a `&str` position is sliced statically with no allocation.
* **Owned text constructors stay owned.** `String::from` and `String::from_str`
  return `String`, `replace` returns `String`, and concatenation is limited to
  `String + &str` and `String += &str` (no `String + String`, no
  `&str + &str`).
* **New error types.** `str::parse_i64` and `str::parse_f64` return
  `Result<_, ParseIntError>` and `Result<_, ParseFloatError>` instead of a
  `String` error; `env::var` returns `Result<String, VarError>`; `io::Error` and
  `env::VarError` implement `error::Error`.
* **Time, file and network API shapes.** `time` gains
  `Duration`/`Instant`/`SystemTime` and the epoch function `unix_epoch()`;
  `File::read`/`write` return
  `Result<usize, Error>`, `File::seek` returns `Result<u64, Error>`,
  `fs::Metadata::size()` returns `u64`, `fs::Metadata::modified()` returns
  `Result<SystemTime, Error>`, and `TcpStream::shutdown` takes a `Shutdown`
  value.
* **Tuple structs are legal syntax** (`struct Meters(i64);`) and `mut` on a
  parameter now has an effect; both were previously an error or ignored.
* **There are no `i128`/`u128` types**, and their literal suffixes are rejected
  by the lexer.
* **New diagnostics**: a literal that does not fit its type is `E0080`, and an
  `i32`/`i64` used as an index or length is a type mismatch (`E0308`) — use
  `as `usize`.

The 2.0 changes (`dyn` and `extern` keywords, trait objects and slices, the
embedded `std` crate, the new `E0038`/`E0046`/`E0407`/`E0053`/`E0118`/`E0369`
diagnostics) still apply when upgrading directly from 1.7.0.

## Benchmarks

Compile-time, runtime and peak-memory measurements are republished with each
release and compared with C, Rust, Python and Node; see
[Benchmarks](21-benchmarks.md) for the current tables, methodology and archive.

## What next

* The language tour starts at [Getting started](01-getting-started.md).
* Modules, files and visibility: [Modules](23-modules.md).
* Packages, `lsaca.toml` and path dependencies: [Packages](24-packages.md).
* The `char` type, UTF-8 strings and Unicode: [Characters and
  Unicode](22-characters-and-unicode.md).
* User-defined generics: [Generics](17-generics.md).
* Traits and trait bounds: [Traits](18-traits.md).
* Lazy iterators: [Iterators](19-iterators.md).
* The builtin hash map: [HashMap](20-hashmap.md).
* Trait objects and dynamic dispatch: [Trait objects](25-trait-objects.md).
* Slices and `str`: [Slices and str](26-slices-and-str.md).
* Fixed-length arrays: [Arrays](27-arrays.md).
* Labelled loops: [Loop labels](28-loop-labels.md).
* Reference fields and lifetimes: [Lifetimes](29-lifetimes.md).
* Error conversion with `From` and `?`: [From and ?](30-from-try.md).
* Unsafe code, raw pointers and C FFI: [Unsafe code and C
  FFI](32-unsafe-and-ffi.md).
* The C-FFI design rationale: [RFC 0005: controlled unsafe and
  FFI](../../rfcs/0005-controlled-unsafe-and-ffi.md).
* The standard library modules: [Standard library
  reference](../stdlib/README.md).
* Why protocols and formatting traits stay compiler-defined:
  [RFC 0003: derive and protocols](../../rfcs/0003-derive-and-protocols.md).
* Why 2.x has no threads, and why concurrency waits for v3.1: [RFC 0004:
  concurrency](../../rfcs/0004-concurrency.md) and [ADR 0002: opt-in
  concurrency](../../adr/0002-concurrency.md).
* Ownership, moves and destruction: [Ownership and
  moves](11-ownership-and-moves.md).
* Non-owning views and the borrow checker: [References and
  borrowing](12-references-and-borrowing.md).
* Every builtin in detail: [Standard library](15-standard-library.md).
* The memory model that ties ownership and ORC together:
  [Memory model](05-memory-model.md).
