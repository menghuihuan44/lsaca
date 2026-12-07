# Appendix A. The Rust difference matrix

Each chapter ends with a table for the feature it taught. This appendix collects
the differences in one place, so you can check a Rust habit quickly without
rereading a chapter. The labels are the same five used throughout the tutorial:

* **Same** — no Rust habit needs to change.
* **Different model** — both languages have the feature, but it works
  differently because the underlying model is different.
* **Not implemented yet** — Rust has it, lsaca does not have it yet, and the gap
  is recorded in [Known limitations](../language/limitations.md) or the
  [roadmap](../language/16-roadmap.md).
* **Design tradeoff** — lsaca deliberately keeps the feature smaller or simpler.
* **Tooling** — the command, manifest or workflow differs.

A row can have more than one cause. The "Why" column names the main one and the
chapter gives the detail.

## Values, ownership and memory

| Rust | lsaca | Label | Why |
| --- | --- | --- | --- |
| Ownership and moves | Ownership and moves | **Same** | One owner; move-only values transfer ownership. |
| Copy via #[derive(Copy, Clone)] | Copy is structural and automatic | **Design tradeoff** | No derive syntax; a structurally copyable type is Copy. |
| Clone via #[derive(Clone)] or manual impl | .clone() exists for every type and is derived structurally | **Design tradeoff** | A second, independent value is always an explicit .clone(). |
| Drop trait | Drop trait | **Same** | Deterministic release at scope exit, reverse declaration order. |
| Box<T> derefs with * and field access | Box<T> accessed with .get()/.set() | **Different model** | Box stays a value; there is no Deref or deref coercion. |
| Rc<T> immutable; RefCell<T> for mutation | Rc<T> is a mutable cell with get/set | **Different model** | Sharing and mutation are one type; no runtime borrow flag. |
| Rc cycles leak unless Weak is used | ORC trial-deletion collector reclaims cycles | **Different model** | The runtime collects candidate subgraphs; there is no Weak. |
| Arc<T>, Send, Sync, threads | None through v3.0; opt-in concurrency in v3.1 | **Not implemented yet** | [ADR 0002](../../adr/0002-concurrency.md) decides opt-in concurrency for v3.1; v3.0 stays single-threaded. |
| String, Vec, Rc, Box are move-only | Same, plus closures and function values | **Same** | Heap-owning values are never copied implicitly. |

## References and lifetimes

| Rust | lsaca | Label | Why |
| --- | --- | --- | --- |
| &T and &mut T | &T and &mut T | **Same** | Shared views or one mutable view; no ownership transfer. |
| Full NLL borrow checker | Single forward pass, conservative | **Different model** | The checker proves aliasing, not memory safety; ORC handles release. Some Rust-accepted programs are rejected. |
| References in containers and aggregates | Allowed in Vec, Box, arrays, Option and Result since 2.6.0; tuple elements and user-defined structs and enums since 2.7.0; HashMap values since 2.8.0, including nested combinations; Rc payloads, mutable-reference elements and mutable-reference closure captures are rejected | **Different model.** Composition is broader than the 2.6 subset but still not Rust's general model; a map whose values store references is shared-only. |
| Reference fields with lifetime parameters | A reference field may omit the lifetime entirely, e.g. `struct S { field: &T }`; the older `&'a T` and `impl<'a> S<'a>` spelling is accepted, then erased | **Different model** | Lifetimes are lightweight: no bounds, variance or outlives relations yet. |
| Option<&T> fields and tuples containing references | Both allowed since 2.7.0, nested in any combination | **Different model** | No lifetime annotation is needed on the field; `'_` is still E0106 and `'static` is E0498. |
| Mutable references to arrays | Rejected | **Not implemented yet** | Use an owning array or restructure the code. |
| Borrow from a method: fn get(&self) -> &T | Rejected (E0106) | **Not implemented yet** | There is no reference input to borrow from; return an owned value or take the reference as a parameter. |
| Reference patterns: match &x { &n => ... } | Rejected; match the reference directly | **Different model** | Bindings become references instead of copying through the pattern. |
| 'static reference fields | Rejected (E0498) | **Not implemented yet** | 'static lifetime support is not part of the 2.x lifetime subset. |
| Closures borrow their environment | Closures capture by value; a shared reference may be captured since 2.7.0 | **Different model** | The closure owns the captured loan; a mutable-reference capture is still E0498. |

## Types, traits and generics

| Rust | lsaca | Label | Why |
| --- | --- | --- | --- |
| Integer literals default i32 | Integer literals default i32 | **Same** | Lengths and indices are usize. |
| No implicit numeric promotion | No implicit numeric promotion | **Same** | Use as to convert. |
| #[derive(...)] attributes | No derive attributes | **Design tradeoff** | Copy, Clone and Debug-style behavior are derived from the type or provided by builtins. |
| impl Copy/Clone for T | Rejected | **Design tradeoff** | Value semantics follow the structure of the type. |
| User traits and generic functions | User traits and generic functions | **Same** | Static dispatch is the default. |
| dyn Trait behind Box/Rc/& | Same four pointer forms | **Same** | Vtable dispatch and object safety have the same shape. |
| dyn Trait by value | Rejected (E0001) | **Same** | Unsized values must live behind a pointer. |
| impl Trait in argument and return position | Use a named generic or dyn | **Not implemented yet** | The parser reports "expected type name, found impl"; return-position impl Trait is not in the 2.5 surface. |
| Associated types and constants in traits | Not declared | **Not implemented yet** | A trait body accepts methods only; type A; and associated constants are parse errors. |
| Trait methods with self by value | Accepted for static dispatch; not object safe for dyn | **Different model** | Object safety rules are checked when the trait is used as dyn. |

## Collections and iteration

| Rust | lsaca | Label | Why |
| --- | --- | --- | --- |
| Vec<T>, String, HashMap<K, V> | Same core types | **Same** | Ownership and mutation rules are the same shape. |
| Vec::sort_by and sort_by_key | Only Vec::sort | **Not implemented yet** | Sorting is limited to the builtin ordered element types. |
| HashMap Entry API | Entry API since 2.8.0: entry(k) returns a borrowed Entry with key, or_insert, or_insert_with and and_modify, plus get, get_mut, get_or_insert and insert | **Different model** | Methods take &mut self, so bind the entry to a local first; chaining on the temporary is E0596. No Occupied/Vacant, or_default, or_insert_with_key or moving the value out. |
| HashMap keys: any Hash + Eq | i64, u64, isize, usize, bool, char, String | **Design tradeoff** | A fixed key set keeps the builtin map simple; i32 is not a key type. |
| Iterators: map, filter, collect, fold | Same adapters and terminals | **Same** | filter receives a reference, so dereference the element. |
| Parenthesized range expression | Write the range directly or bind it first | **Not implemented yet** | The parser does not accept (a..b) as a range yet; the error is "expected ')', found ..". |
| Collecting references: iter().collect::<Vec<&T>>() | Accepted since 2.7.0 | **Different model** | The collected Vec adopts the iterator's loan, so the source stays borrowed while the Vec lives; the target type must still be written as a concrete Vec<T>. |

## Errors, modules and packages

| Rust | lsaca | Label | Why |
| --- | --- | --- | --- |
| Option<T>, Result<T, E> | Option<T>, Result<T, E> | **Same** | Some/None, Ok/Err, unwrap, map, and_then and ? follow the same shape. |
| ? converts errors with From | ? converts errors with From | **Same** | From is in the core prelude. |
| Panics and exit 101 | Panics and exit 101 | **Same** | A panic aborts the program in the same way. |
| Diagnostic codes E0382, E0498, E0499, E0502 | Same codes where the rule matches | **Same** | Codes are part of the error index and are stable enough to search. |
| Some borrow-checker diagnostics | Different or more conservative | **Different model** | The checker is intentionally simpler; the code still explains the rule. |
| mod and use | mod and use | **Same** | A module is a file loaded with mod name; use brings items into scope. |
| Crate root and package layout | src/main.ls or src/lib.ls, lsaca.toml | **Tooling** | There are no crates in the Cargo sense. |
| Path dependencies with version numbers | Path dependencies only | **Not implemented yet** | No registry, no version solving, no lockfile, no workspace. |

## Command line and tooling

| Rust | lsaca | Label | Why |
| --- | --- | --- | --- |
| cargo new | lsaca new DIR | **Tooling** | Creates a binary package skeleton. |
| cargo new --lib | lsaca new --lib DIR | **Tooling** | Creates lsaca.toml and src/lib.ls with a pub fn add starter; lsaca check is the next command because a library has no entry point. |
| cargo init | lsaca init [DIR] | **Tooling** | Adds package files to an existing directory; refuses an existing manifest, src/main.ls or src/lib.ls and leaves other files alone. |
| cargo init --lib | lsaca init --lib [DIR] | **Tooling** | Writes the library layout into an existing directory; the same conflict rules apply. |
| cargo new --name NAME DIR | lsaca new --name NAME DIR | **Tooling** | Overrides the directory-derived package name. lsaca validates the explicit name strictly (lowercase ASCII letters, digits and _; not a keyword or std) instead of accepting hyphens or uppercase, and writes nothing when it is invalid. |
| cargo init --name NAME | lsaca init --name NAME | **Tooling** | The same explicit-name rule in an existing directory; an invalid name exits 2 and writes no manifest. |
| cargo run | lsaca run [FILE] | **Tooling** | With no file, runs the nearest package. |
| cargo build, --release | lsaca build, -r/--release | **Tooling** | Copies the executable to the current directory or -o. |
| cargo check | lsaca check | **Same** | Type-check only, no executable. |
| cargo check --all-targets | lsaca check --all-targets | **Tooling** | Type-checks the package root and every top-level tests/*.ls program without building; there are no separate lib/bin/example/bench targets to select. |
| cargo build --all-targets | lsaca build --all-targets | **Tooling** | Builds the package executable and every top-level tests/*.ls program without running them; -o applies to the package executable, and the test binaries stay in the build cache. A library package has no executable root, so use lsaca test --no-run there. |
| cargo clean | lsaca clean | **Tooling** | Removes only sixteen-hex build-cache entries, not a target/ tree and not the runtime object cache. |
| cargo test | lsaca test [--filter NAME] [--exact] [--skip NAME] [--list] | **Different model** | Each top-level tests/*.ls file is an ordinary program with fn main, compiled as its own binary. There are no #[test] attributes; tests see only public items. --filter/--exact and --skip select tests, as in Cargo. |
| cargo test --no-run | lsaca test --no-run | **Tooling** | Compiles and builds every selected test without executing it; the output says compiled instead of passed. |
| cargo doc | lsaca doc [--print] | **Tooling** | Opens the published Markdown tutorial and reference; no API pages are generated from items. --print prints the URL without opening a browser. |
| cargo fmt | lsaca fmt | **Same** | Formats a file or a package source tree. |
| cargo help | lsaca help [COMMAND] | **Tooling** | Focused help pages are part of the single binary; the command also accepts --help. |
| `cargo add NAME` | `lsaca add NAME --path DIR` | **Tooling** | Records a path dependency in the nearest `lsaca.toml`. There is no registry, version requirement, git source or rename syntax; `NAME` must equal the dependency package name, and `DIR` must be a library package with `src/lib.ls`. Comments and other entries are preserved. |
| `cargo remove NAME` | `lsaca remove NAME` | **Tooling** | Deletes the dependency declaration line and leaves the (possibly empty) `[dependencies]` table in place. Removing an undeclared name is an error. |
| `cargo tree`, `cargo tree --depth N` | `lsaca tree [--depth N]` | **Tooling** | Prints the resolved path-dependency tree with each package's name, version and directory relative to the root. A shared dependency is expanded once and marked `(*)` on later appearances; `--depth N` stops N levels below the root (`0` prints only the root), and the command never builds or changes anything. |
| crates.io and Cargo.lock | No registry or lockfile | **Not implemented yet** | Out of scope for 2.x; path dependencies cover the intended use. |
| rustup toolchains | One installed lsaca binary | **Tooling** | No toolchain manager. |
| rustc --edition | Edition 2024 manifest field | **Tooling** | The edition is part of the package manifest. |

## Rust habits that do not transfer

These are the mistakes Rust users make most often in lsaca. Each one is a
five-second check, not a redesign:

1. **Do not write #[derive(Copy, Clone)].** Copy and Clone are structural; the
   attribute syntax does not exist.
2. **Do not reach for Rc<RefCell<T>>.** Rc<T> is already mutable; use get and
   set, and clone the handle when another owner is needed.
3. **A shared reference may be captured by a closure since 2.7.0**, and the
   closure owns that loan. Do not capture a `&mut T`; clone the value or share
   an Rc handle instead.
4. **Do not return &T from a method that only takes &self.** Return an owned
   value, or pass the borrow in as a parameter.
5. **Collecting references is accepted since 2.7.0**, but the resulting
   `Vec<&T>` keeps the source borrowed; clone the values when the Vec must
   outlive the borrow.
6. **Do not call sort_by; do bind an Entry before using it.** Use Vec::sort.
   The Entry API exists since 2.8.0, but its methods take &mut self, so write
   `let mut entry = map.entry(k);` before `entry.or_insert(v)`;
   `get/match/insert` and `get_or_insert` remain valid.
7. **Do not dereference a Box with *.** Use .get() and .set(); Box is not a
   Deref type.
8. **Do not expect cargo doc-style API pages, workspaces or a registry.** The
   documentation is published Markdown that `lsaca doc` opens, not pages
   generated from items. Those are tooling gaps, not language semantics; the
   CLI is deliberately small.
9. **Do not expect 'static fields or Weak.** Neither is in the 2.x model.
10. **Do watch which map accessors accept references.** Since 2.8.0 a shared
    reference may be a HashMap value, and arrays, Vec, Box, Option and Result
    have accepted them since 2.6.0 and tuples and user-defined types since
    2.7.0. Keys stay owned. Rc payloads, mutable-reference values and mutable
    accessors on a map whose values store references are still E0498; use owned
    keys and values when the code needs get_mut or entry.
11. **Do not look for #[test] attributes or unit-test modules.** Add a
    program under tests/ and run lsaca test. A test is an ordinary binary and
    sees the package through its public API only. Use lsaca test --no-run to
    compile it without running, and --filter, --exact or --skip to narrow the
    selection. A later lsaca build --all-targets builds the executable and
    every test in one run without executing them.

## Where the model is going

The [roadmap](../language/16-roadmap.md) records the direction. For this
comparison the important points are:

* v2.6 shipped references in owned containers (Vec, Box, arrays, Option and
  Result payloads, including nested combinations) and fixed two loan-leak
  soundness holes around unwrap/expect and reference-typed field projections.
  That removes several "not implemented yet" rows above.
* v2.7 shipped reference composition and closure capture: shared references in
  tuples and user-defined types, collected `Vec<&T>` views, and closures that
  capture shared references. That removes the tuple, collect and closure rows
  above.
* v2.8 shipped shared references as HashMap values and the borrowed Entry API
  (RFC 0008). Map loans are tracked at whole-map granularity, and a map whose
  values store references only permits shared access. Rc payload references,
  mutable-reference elements and variance/outlives relations remain later work.
* v3.0 freezes the single-threaded contract; v3.1 implements opt-in concurrency
  (Arc, Send, Sync and threads) per [ADR 0002](../../adr/0002-concurrency.md).
  Until then, single-threaded is the contract.

## Reporting a difference

If you find a Rust habit that this matrix does not cover, the useful report is a
small program plus the two commands you ran, for example lsaca check prog.ls and
rustc prog.rs. A difference is a documentation bug when the reference page and
the compiler disagree; it is a feature request when the compiler behaves as
documented and you want the Rust behaviour. The
[contributing guide](../README.md#building-the-compiler) explains where the
language reference, the error index and the tutorial live.
