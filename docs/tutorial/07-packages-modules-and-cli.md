# 7. Packages, modules and the command line

A program that fits in one file is a good place to start, but real programs
outgrow one file. lsaca groups code with modules and ships it with packages,
just as Rust does. The toolchain, however, is deliberately smaller: there is no
Cargo, no registry and no lockfile. One binary checks, builds, runs, formats and
packages everything.

This chapter covers the module system, the package manifest, package mode on
the command line, and the differences you will notice coming from Cargo. The
complete references are [Modules](../language/23-modules.md) and
[Packages](../language/24-packages.md).

## Modules

A module is a named scope. Items are private by default; `pub` makes them
visible to the parent and to paths that can reach the parent. Modules can be
declared inline and nested:

```ls
mod geometry {
    pub fn area(width: i64, height: i64) -> i64 {
        width * height
    }

    pub mod solid {
        pub fn volume(width: i64, height: i64, depth: i64) -> i64 {
            width * height * depth
        }
    }
}

fn main() {
    println!("{}", geometry::area(2, 3));
    println!("{}", geometry::solid::volume(2, 3, 4));
}
```

Output:

```text
6
24
```

A path starts with `crate` (the current package root), `self` (the current
module), `super` (the parent module), or the name of an item visible in the
current module. `geometry::area` works from the root because `geometry` is
declared there. Inside `geometry::solid`, the same function is reachable as
`super::area` or `crate::geometry::area`.

Modules do not inherit the names around them. Moving a function into a module
does not also move the imports and items of the parent scope; a bare `area()`
inside `solid` would be an unresolved name. Use a path or add a `use`.

## Privacy and paths

The default visibility is private: an item is visible in its own module and in
that module's descendants. The `pub` keyword widens this. A private function
cannot be called through a public path:

```ls,compile-fail
mod tools {
    pub fn add(a: i64, b: i64) -> i64 {
        a + b
    }

    fn secret() -> i64 {
        42
    }
}

fn main() {
    println!("{}", tools::add(1, 2));
    println!("{}", tools::secret());
}
```

Error:

```text
error[E0603]: function 'secret' is private
   --> example-02.ls:13:27
    |
 13 |     println!("{}", tools::secret());
    |                           ^^^^^^

lsaca: example-02.ls: could not compile example-02.ls due to previous error(s)
```

The visibility forms are `pub`, `pub(crate)`, `pub(super)` and
`pub(in path)`, where `path` must name an ancestor module. Struct fields have
their own visibility: a public struct can have a private field, and another
module cannot read it or build the struct with a literal that names that field
(`E0616` and `E0451`). `pub(crate)` stops a public module from exporting an
item beyond the crate; `pub(super)` exposes it only to the parent.

Visibility is checked against the module path, not against the file. A private
function in a parent module is visible in a child module, but not the other way
around. The full set of module errors is listed on the
[error codes](../language/31-error-codes.md) page.

## Modules in separate files

An external module is declared with `mod name;`. The compiler looks for the
file in the directory of the module that declares it, trying `name.ls` first
and `name/mod.ls` second:

```ls,tree
--- main.ls
mod math;

use crate::math::{add, mul as times};

fn main() {
    println!("{}", add(2, 3));
    println!("{}", times(4, 5));
    println!("{}", math::tables::triple(14));
}
--- math.ls
pub mod tables;

pub fn add(a: i64, b: i64) -> i64 {
    a + b
}

pub fn mul(a: i64, b: i64) -> i64 {
    a * b
}
--- math/tables.ls
pub fn triple(value: i64) -> i64 {
    value * 3
}
```

Output:

```text
5
20
42
```

Because the root file declares `mod math;`, the compiler loads `math.ls`; that
file declares `pub mod tables;`, and the module directory for a file-style
module `math` is `math/`, so `math/tables.ls` is loaded. An inline module
`mod tables` inside `math.ls` would instead look in `math/tables/`. The rules
are applied recursively.

The search is exact. The compiler does not scan a directory to discover
modules, and only `.ls` files participate. If both `math.ls` and `math/mod.ls`
exist the program is rejected with `E0761`; if neither exists, the error is
`E0583` and lists the candidate paths. A module must be declared before it can
be used.

Imports are per module. `use crate::math::{add, mul as times};` binds `add`
and `times` only in the root module. A module that wants them must import them
again. Imports can name one leaf per line, a group with `{...}`, or an alias
with `as`. Glob imports such as `use crate::math::*;` are not supported: the
parser accepts the syntax, but the resolver rejects it with `E0432`. Re-export
an item with `pub use` when a package should expose it at a friendly path.

Modules exist only for the checker. They are erased before code generation,
and the whole program is lowered to one C translation unit; names are mangled
with their module path so two modules can define the same function name.

## Packages

A package is a directory with a manifest named `lsaca.toml` and exactly one
crate root:

- `src/main.ls` makes a binary package;
- `src/lib.ls` makes a library package.

The root file is the crate root, so `crate` in either one means that package.
A package cannot have both roots: `E0001` reports
`package 'both' has both src/main.ls and src/lib.ls`. A library package has no
`fn main` and can only be checked; `run`, `build` and `emit-c` need a binary
root. A binary root without `fn main` is reported as `E0601` by `check`.

The manifest is a strict, line-oriented subset of TOML:

```text
[package]
name = "hello_app"
version = "0.1.0"

[dependencies]
util = { path = "../util" }
```

Only the `[package]` and `[dependencies]` tables are allowed. `name` is
required and must be a lowercase identifier; `version` is optional and defaults
to `0.1.0`. The version is metadata: there is no version selection and no
registry to publish to. Dependency entries are inline tables with exactly one
`path` key. The path is relative to the manifest's directory, and the
dependency must be a library package with its own `lsaca.toml` and
`src/lib.ls`.

The key in `[dependencies]` does not have to match the dependency's package
name in a hand-written manifest. Imports use the dependency's `name`, not the
key. `lsaca add` enforces the match instead of writing that trap, because lsaca
has no rename syntax; keeping the two equal is the safe habit.

Everything else that `Cargo.toml` allows is absent: arrays, numbers, booleans,
dotted keys, multi-line strings, other tables, features, profiles, build
scripts, `[lib]` and `[bin]` sections, git dependencies, version requirements,
a lockfile and workspaces. A manifest problem is reported as `E0001` with a
span into `lsaca.toml` before any source file is read. The next example puts a
`[build]` table in a manifest:

```ls,tree,package=broken,compile-fail
--- broken/lsaca.toml
[package]
name = "broken"

[build]
opt-level = "3"
--- broken/src/main.ls
fn main() {
    println!("never checked");
}
```

Error:

```text
lsaca: error[E0001]: unknown section `[build]`; expected `[package]` or `[dependencies]`
  --> lsaca.toml:4:2
   |
 4 | [build]
   |  ^^^^^
```

The error is not a compiler diagnostic with a source line; it points into the
manifest. No summary line follows because the package graph was rejected before
the program was checked.

## Dependencies and the package graph

Dependencies are resolved before sources are loaded. Starting at the root
manifest, the compiler follows every `path` entry depth first and builds a
graph. The graph is deterministic: dependencies come before the packages that
need them, and the root package comes last. The same directory reached through
two paths is loaded once; two different directories that declare the same
package name are an error; cycles and self-dependencies are errors. All of these
are `E0001` manifest errors that name the chain.

A package name is importable from anywhere in the graph, as if it were a module
at the crate root. The root package can import any public item from any package
in the graph, not just its direct dependencies. A dependency cannot import the
root: it sees only its own dependencies. The module visibility rules apply
across packages too, so a `pub` item is visible, `pub(crate)` is not, and a
private item stays inside its package. This example has a binary `app` and a
path dependency `util`:

```ls,tree,package=app
--- app/lsaca.toml
[package]
name = "app"
version = "1.0.0"

[dependencies]
util = { path = "../util" }
--- app/src/main.ls
use util::text::excited;
use util::triple;

fn main() {
    println!("triple: {}", triple(14));
    let word = "done";
    println!("{}", excited(word));
}
--- util/lsaca.toml
[package]
name = "util"

[dependencies]
--- util/src/lib.ls
pub mod text;

pub fn triple(value: i64) -> i64 {
    value * 3
}
--- util/src/text.ls
pub fn excited(text: String) -> String {
    format!("{}!", text)
}
```

Output:

```text
triple: 42
done!
```

The library `util` declares `pub mod text;` and a public function `triple`.
Both are reachable through the package name. The `[dependencies]` table in
`util/lsaca.toml` is empty, but present: the table is allowed and an empty one
is the normal way to say "no dependencies".

A library package is checked but never produces an executable. `lsaca check`
works without a `src/main.ls` and prints a confirmation line to standard error:

```ls,tree,package=lib,check
--- lib/lsaca.toml
[package]
name = "lib"
--- lib/src/lib.ls
pub fn answer() -> i64 {
    42
}
```

Output:

```text
lsaca: package 'lib': ok
```

## Package mode

When no `FILE.ls` argument is given, `run`, `build`, `check` and `emit-c`
walk up from the current directory to the nearest `lsaca.toml` and operate on
that package. This means they work from any subdirectory. With a `FILE.ls`
argument they keep their single-file behaviour and the manifest is ignored
entirely.

| Command | With `FILE.ls` | With no file argument |
| --- | --- | --- |
| `lsaca run` | checks, builds and runs that file | runs the package's `src/main.ls` |
| `lsaca build` | builds that file | builds an executable named after the package |
| `lsaca check` | checks that file | checks the whole package graph |
| `lsaca emit-c` | writes C for that file | writes C for the whole graph |
| `lsaca fmt` | formats that file | formats every module of the package |

The options keep their meaning in package mode: `-r` or `--release` selects
the optimized profile, `-o DIR` chooses the output directory, and arguments
after `--` are forwarded to the program by `lsaca run`. `lsaca build` names
the executable after the package (`demo.exe` on Windows, `demo` elsewhere) and
writes it to the output directory, which defaults to the current directory.
`lsaca emit-c` defaults to a directory named after the package with a `_c`
suffix. The compiler keeps intermediate objects in a content-addressed build
cache rather than in a `target` directory; `lsaca clean` removes those cache
entries, but not the executable you asked `lsaca build` to write.

`lsaca build --all-targets` builds the package executable and every top-level
`tests/*.ls` program without running the tests; the test binaries stay in the
cache, and `-o` applies only to the package executable.

There is no separate per-package artifact. The whole graph is parsed, checked
and lowered into one monomorphized C program, and one `fn main` from the root
package's root module is the entry point. Changing any file in the graph
re-checks the graph and rebuilds the executable; the build cache is shared with
single-file builds. This is why package mode is fast for small projects and why
it does not offer incremental per-crate compilation.

Outside a package, package mode is a usage error:

```console
lsaca check
```

```text
lsaca: no lsaca.toml found in this directory or any parent directory
lsaca: run 'lsaca help' for usage
```

The exit code is `2`. An empty directory is not a package.

## Creating a package

`lsaca new [--lib] [--name NAME] <DIR>` creates a package in a new directory.
Without a flag the package is binary:

```console
lsaca new demo
```

```text
lsaca: created binary package 'demo' in demo
lsaca: next: cd demo && lsaca run
```

The directory then contains:

```text
demo/
├── lsaca.toml
└── src/
    └── main.ls
```

The manifest has `name = "demo"` and `version = "0.1.0"`; `src/main.ls`
contains the usual `Hello, world!` program. By default the package name is
derived from the final path component: it is lowercased, characters other than
ASCII letters, digits and `_` become `_`, a leading digit gets a `_` prefix,
and a keyword gets a `_` suffix. So `lsaca new My-Pkg` creates a package named
`my_pkg`.

`--name NAME` sets the package name explicitly when the directory name is not a
good identifier:

```console
$ lsaca new --name demo_v2 renamed-dir
lsaca: created binary package 'demo_v2' in renamed-dir
lsaca: next: cd renamed-dir && lsaca run
```

An explicit name is validated, not rewritten: it must start with a lowercase
ASCII letter or `_`, contain only lowercase ASCII letters, digits and `_`, and
cannot be a keyword or `std`. `--name my-app` and `--name match` are usage
errors (exit code `2`) that create nothing. Parent directories are created as
needed. `lsaca new` takes exactly one directory argument plus the optional
`--lib` and `--name`; there is no `--bin` or `--vcs`. It refuses a path that
exists as a file, and it refuses a directory that already exists and is not
empty.

`--lib` creates a library package: a `src/lib.ls` root, no `src/main.ls`, and a
starter `pub fn add` function. The suggested next command is `lsaca check`
because a library has no entry point:

```console
lsaca new --lib mathlib
```

```text
lsaca: created library package 'mathlib' in mathlib
lsaca: next: cd mathlib && lsaca check
```

`lsaca init [--lib] [--name NAME] [DIR]` does the same setup in an existing
directory, or in the current directory when `DIR` is omitted. It refuses to run
if `lsaca.toml`, `src/main.ls` or `src/lib.ls` already exists, and it leaves
any other files alone:

```console
mkdir existing
lsaca init existing
```

```text
lsaca: created binary package 'existing' in existing
lsaca: next: cd existing && lsaca run
```

With `--lib`, `init` writes the library layout instead:

```console
mkdir existinglib
lsaca init --lib existinglib
```

```text
lsaca: created library package 'existinglib' in existinglib
lsaca: next: cd existinglib && lsaca check
```

The package name follows the same rules as `lsaca new` — derived from the final
path component, or set explicitly with `--name NAME` and validated rather than
rewritten. From inside the directory the last line is `lsaca: next: lsaca run`
(or `lsaca: next: lsaca check` for a library) instead.

Every command has a focused help page. `lsaca help <COMMAND>` and
`lsaca <COMMAND> --help` print the same page, while bare `lsaca help` prints the
overview:

```console
lsaca help init
```

```text
lsaca init - set up a package in an existing directory

USAGE:
    lsaca init [--lib] [--name NAME] [DIR]

Creates lsaca.toml and src/main.ls in an existing directory, by default the
current directory, or src/lib.ls with --lib. Refuses to run when lsaca.toml,
src/lib.ls or src/main.ls already exist. The package name defaults to the
directory name made into an identifier; --name sets it explicitly and must
already be a valid package name.

OPTIONS:
    --lib                        create a library package instead of a binary
    --name <NAME>                set the package name (default: the directory name)
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   the directory is missing or already contains a package
    2   command line usage error
```

## Tests

A package can carry executable tests in a top-level `tests/` directory. A test
is an ordinary `*.ls` program with a `fn main`; `lsaca test` compiles each test
file as its own binary against the package and runs it:

```text
demo/
├── lsaca.toml
├── src/
│   └── lib.ls
└── tests/
    └── math.ls
```

If `src/lib.ls` declares `pub fn double`, the test imports it through the
package name:

```text
use demo::double;

fn main() {
    assert_eq!(double(21), 42);
}
```

```console
$ lsaca test
running 1 test

test test_math ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out
```

Passing `--no-run` compiles and builds the selected tests without executing
them. This is the quickest way to check that a test still compiles when it
would be slow or destructive to run:

```console
$ lsaca test --no-run
compiling 1 test

test test_math ... compiled

test result: ok. 1 compiled; 0 failed; 0 ignored; 0 filtered out
```

When tests run, the process exit status is the verdict: `0` passes, a panic or
any non-zero status fails, and a compile or build error is a failure too. The
test name is `test_` plus the file stem (`tests/math.ls` prints as `test_math`;
characters outside ASCII letters, digits and `_` become `_`), and only files
directly under `tests/` are discovered. Tests are separate crates, so they see
the package's public items but not its private ones. `--filter <SUBSTRING>` runs
a subset and `--exact` requires the whole file stem to match the filter;
`--skip <SUBSTRING>` excludes matching tests and may be repeated. Tests removed
by either option are counted as filtered out. `--list` prints the final
selection without compiling, `--no-run` compiles and builds without running,
and `-r` builds optimized tests. A package with no `tests` directory has zero
tests and exits `0`; running the command outside a package is a usage error
(`2`).

```console
$ lsaca test --filter math
running 1 test

test test_math ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out
```

## The command line compared with Cargo

Rust ships two tools that matter here: `rustc` compiles a crate and `cargo`
manages packages. lsaca folds both jobs, plus the formatter, into one binary.
The commands are similar enough to be familiar, but the package-manager surface
is much smaller.

| Task | Rust | lsaca |
| --- | --- | --- |
| Create a binary package | `cargo new demo` | `lsaca new demo` |
| Create a library package | `cargo new demo --lib` | `lsaca new --lib demo` |
| Create a package with an explicit name | `cargo new --name demo_v2 renamed-dir` | `lsaca new --name demo_v2 renamed-dir` |
| Initialise an existing directory | `cargo init` | `lsaca init`, or `lsaca init DIR` |
| Initialise a library package | `cargo init --lib` | `lsaca init --lib`, or `lsaca init --lib DIR` |
| Initialise with an explicit name | `cargo init --name demo_v2` | `lsaca init --name demo_v2` |
| Run | `cargo run -- args` | `lsaca run -- args`, or `lsaca run file.ls` |
| Check | `cargo check` | `lsaca check`, or `lsaca check file.ls` |
| Check every target | `cargo check --all-targets` | `lsaca check --all-targets` |
| Build every target | `cargo build --all-targets` | `lsaca build --all-targets` |
| Test | `cargo test` | `lsaca test [--filter NAME] [--exact] [--skip NAME] [--list]` |
| Compile tests without running them | `cargo test --no-run` | `lsaca test --no-run` |
| Release build | `cargo build --release` | `lsaca build -r` |
| Build output | `target/debug`, `target/release` | Current directory or `-o DIR` |
| Clean build cache | `cargo clean` | `lsaca clean` |
| Add a dependency | `cargo add NAME` or edit `Cargo.toml` | `lsaca add NAME --path DIR`, or edit `lsaca.toml` |
| Remove a dependency | `cargo remove NAME` | `lsaca remove NAME` |
| Print the dependency tree | `cargo tree [--depth N]` | `lsaca tree [--depth N]` |
| Registry | crates.io | None |
| Git dependencies | Yes | No; path dependencies only |
| Lockfile | `Cargo.lock` | None |
| Workspaces | `[workspace]` | None |
| Features and profiles | Yes | No; two fixed profiles selected by `-r` |
| Manifest format | Full TOML subset of Cargo's schema | Strict line-oriented `[package]` and `[dependencies]` only |
| Formatter | `cargo fmt` / `rustfmt` | `lsaca fmt` |
| Focused help | `cargo build --help` | `lsaca build --help` or `lsaca help build` |
| Documentation | `cargo doc` | `lsaca doc [--print]` |
| Emit C | No standard equivalent | `lsaca emit-c` |

Two practical differences follow from this table. First, `lsaca run` with no
file argument is the package equivalent of `cargo run`, but `lsaca run file.ls`
is a single-file shortcut with no Cargo counterpart. Second, a package has no
lockfile because nothing is fetched: the dependency graph is recomputed from the
manifests on disk on every build. That also means there is no lockfile to commit
and no version resolution to reproduce.

`lsaca clean` is narrower than `cargo clean`: it removes the content-addressed
entries of the compiler build cache and leaves unrelated files and the separate
runtime object cache where they are. There is no `target` directory to delete.

The missing workspace is deliberate. Each package is its own root with its own
manifest; path dependencies connect packages into a graph. If you need several
binaries that share code, make the shared code a library package and add a path
dependency from each binary package. There is no `[workspace]` table and no
`--workspace` flag.

The unified binary also changes the flags. `lsaca new` has no `--bin` or
`--vcs` option; the directory name determines the package name unless
`--name NAME` overrides it. An explicit name is validated strictly, whereas
Cargo accepts hyphens and uppercase letters in package names. The `--lib`
option selects the library layout, and `-h`/`--help`, like the same option on
every command, prints focused help. `lsaca run` does not take
`--package` or `--bin`, because there is no workspace to select from. `lsaca fmt`
formats one file or every module of a package; there is no separate formatter
executable to install.

Exit codes are part of the command-line contract: `0` success, `1` compile or
build error, `2` usage error, `101` a panic in the compiled program. Cargo uses
`101` for its own errors; lsaca reserves `101` for the running program and uses
`2` for command-line mistakes.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Modules and `use` | `mod`, `use`, nested modules | The same shapes | **Same.** Paths, aliases, groups and `pub use` work as expected. |
| Module file discovery | `foo.rs` or `foo/mod.rs`, plus `mod.rs` conventions | `foo.ls` or `foo/mod.ls`; no `mod.rs` | **Design tradeoff.** The lookup is a fixed two-candidate search with no directory scanning; the module directory follows from the file that declared it. |
| Glob imports | `use foo::*;` | Parsed but rejected with `E0432` | **Not implemented yet.** Import each name explicitly. |
| Visibility | `pub`, `pub(crate)`, `pub(super)`, `pub(in path)` | The same four forms | **Same.** Struct fields have independent visibility in both languages. |
| Package manifest | `Cargo.toml` plus `Cargo.lock` | `lsaca.toml`; no lockfile | **Tooling.** One strict manifest with `[package]` and path `[dependencies]`. |
| Add or remove a path dependency | `cargo add` / `cargo remove`, with registries, versions and git support | `lsaca add NAME --path DIR` / `lsaca remove NAME`, path only | **Tooling.** The commands edit the manifest only; only path dependencies exist, with no registry, version solver, rename syntax or git source. NAME must equal the dependency package name. |
| Dependency tree | `cargo tree` prints the resolved graph with features and target filters; `--depth N` limits its depth | `lsaca tree [--depth N]` prints name, version and relative path for every package | **Tooling.** It reads manifests only and has no registry, feature or target selection to show; a shared dependency is expanded once and marked `(*)` afterwards. `--depth 0` prints only the root and the default is unlimited. |
| Registry and git dependencies | crates.io, git, version requirements | Path dependencies only | **Not implemented yet.** There is no network client and no version solver. |
| Workspaces | `[workspace]` and `--workspace` | None | **Not implemented yet.** Use path dependencies between separate packages. |
| Create a package | `cargo new`, `cargo new --lib`, `cargo init` | `lsaca new`, `lsaca new --lib`, `lsaca init` | **Tooling.** `--lib` selects the library layout; `--name` overrides the directory-derived name, with stricter validation than Cargo. |
| Build model | `rustc` compiles each crate separately | Whole graph lowered to one C program | **Different model.** There are no crate artifacts; the C output is the program. |
| Tests | `cargo test`; `#[test]` functions in the crate | `lsaca test`; top-level `tests/*.ls` programs | **Different model.** A test is an ordinary program with `fn main`; there are no test attributes, and tests see only public items. `--filter`, `--exact` and `--skip` select tests; `--no-run` compiles without executing. |
| Check every target | `cargo check --all-targets` | `lsaca check --all-targets` | **Tooling.** Type-checks the package root and every top-level `tests/*.ls` program without building; there are no library, example or benchmark targets to select. |
| Build every target | `cargo build --all-targets` | `lsaca build --all-targets` | **Tooling.** Builds the package executable and every top-level test as its own binary, without running them; a library package has no executable root, so `lsaca test --no-run` is the library equivalent. |
| Manifest subset | Cargo's TOML schema | Strict line-oriented subset | **Design tradeoff.** The parser is small and its errors have manifest spans; features and profiles are not planned for this manifest. |
| Editions | `edition = "2021"` etc. | No edition field | **Design tradeoff.** There is one language version. |
| Formatter | `cargo fmt`, separate `rustfmt` binary | `lsaca fmt` | **Tooling.** Formatting is a subcommand of the compiler. |
| Focused help | `cargo <command> --help` | `lsaca help <command>`, `lsaca <command> --help` | **Same.** Both print per-command usage; lsaca also has a standalone `help` command. |
| Documentation | `cargo doc` opens generated API docs | `lsaca doc` opens the published Markdown documentation | **Tooling.** The site is written and verified as Markdown; no API pages are generated from items. `--print` prints the URL without opening a browser. |
| Build cache cleanup | `cargo clean` | `lsaca clean` | **Tooling.** Removes content-addressed cache entries only, leaving unrelated files and the runtime object cache. |
| Emit C | No standard equivalent | `lsaca emit-c` | **Tooling.** The generated C project is a first-class output. |

The everyday experience is close to Cargo until you reach for a feature that
does not exist. `lsaca new`, `lsaca init`, `lsaca run`, `lsaca check`,
`lsaca test` and `lsaca build -r` cover most of what `cargo new`, `cargo init`,
`cargo run`, `cargo check`, `cargo test` and `cargo build --release` do,
`lsaca check --all-targets` type-checks the tests as well as the root,
`lsaca build --all-targets` builds them, `lsaca tree` shows the dependency
graph, `lsaca clean` clears the build cache, and `lsaca doc` opens the published
documentation. The gaps are package management, not compilation.

### Migrating from Rust

* Map `cargo new`, `cargo init`, `cargo run`, `cargo build`,
  `cargo check`, `cargo test` and `cargo fmt` to the `lsaca`
  commands of the same names.
* Use `lsaca add NAME --path DIR` and `lsaca remove NAME` for path
  dependencies; there is no registry, version requirement, git source or
  workspace.
* Put tests in top-level `tests/*.ls` as ordinary programs with `fn main`;
  select them with `--filter`, `--exact`, `--skip` and `--no-run`.
* There is no lockfile or edition field, and `--lib` is chosen when the
  package is created rather than by a target table.

## Summary

* Modules are declared with `mod` and reached with paths; items are private
  unless marked `pub`.
* An external module is loaded from `name.ls` or `name/mod.ls` next to the
  declaring module; the compiler does not scan directories.
* A package is `lsaca.toml` plus `src/main.ls` (binary) or `src/lib.ls`
  (library).
* The manifest has only `[package]` with `name`/`version` and
  `[dependencies]` with path entries.
* Package mode walks up to the nearest manifest; a `FILE.ls` argument bypasses
  the package.
* There is no Cargo, registry, lockfile or workspace; `lsaca new` and
  `lsaca init` create binary packages by default, `--lib` gives the library
  layout, and `--name NAME` overrides the directory-derived package name.
* `lsaca test` runs top-level `tests/*.ls` programs; each is an ordinary
  program with `fn main`, so there are no `#[test]` attributes. `--no-run`
  compiles and builds them without executing; `--filter`/`--exact` and
  `--skip` narrow the selection. `lsaca check --all-targets` type-checks and
  `lsaca build --all-targets` builds the root plus every test in one run.
* `lsaca help <command>` and `lsaca <command> --help` print focused help;
  `lsaca doc` opens the published documentation and `lsaca clean` removes only
  the compiler build cache.

## Exercises

1. Move `geometry::solid::volume` into its own inline module and call it with
   `super`, `self` and `crate` paths. Which forms compile from which module?
2. Split a two-file program into a package with `src/main.ls` and a second
   module, then run `lsaca check` from a subdirectory of the package.
3. Create a library package with `lsaca new --lib`, add it as a path dependency
   of a binary package, and import one public item from it.
4. Try a glob import. Read the `E0432` diagnostic, then rewrite the import as
   a group with explicit names.
5. Add a `tests/` directory with one passing and one failing test. Run
   `lsaca test`, then `lsaca test --filter`, `--exact`, `--skip`, `--list` and
   `--no-run`. Which exit codes do you see?

Next: [8. Error handling](08-error-handling.md).
