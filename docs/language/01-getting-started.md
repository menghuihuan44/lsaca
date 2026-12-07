# Getting started

This page takes you from an empty directory to a running lsaca program, then
explains the command-line interface, the generated C project, build profiles and
diagnostics. The language itself starts in
[Program structure](02-program-structure.md).

## Requirements

To build the compiler you need:

* Rust 1.100.1 or newer (stable) and Cargo.
* No third-party crates: the workspace is dependency-free.

To compile lsaca programs to native executables you also need:

* A C17 compiler: GCC or Clang. On Windows the MSYS2 UCRT64 GCC toolchain is the
  supported configuration.
* A C standard library with the usual `libm` math functions (on Unix-like
  systems the emitted project links `m` automatically).

CMake is **not** required: since version 1.2.0 the compiler invokes the C
compiler directly by default. CMake 3.16 or newer (plus Ninja or MinGW
Makefiles) is only needed if you pass the global `--cmake` flag to build
through the generated CMake project instead.

## Build and install

From the repository root:

```console
cargo build --release
./target/release/lsaca version
```

Expected output:

```text
lsaca 2.9.0
```

The compiler is a single binary at `target/release/lsaca` (`lsaca.exe` on
Windows). Copy it anywhere on your `PATH`; it finds the C compiler through
ordinary environment variables (`CC`, or `LSACA_CC` to override). CMake is only
looked up when `--cmake` is used.

## Your first program

Create `hello.ls`:

```ls
fn main() {
    println!("hello, world!");
}
```

Output:
```text
hello, world!
```
```

Compile and run it with a single command:

```console
lsaca run hello.ls
```

`lsaca run` type-checks the program, generates C, builds an executable in the
build cache and runs it. The program's exit status becomes the command's exit
status (a panic therefore shows up as exit code 101; see
[Exit codes](#exit-codes) below).

To produce a standalone executable next to your source, use `lsaca build`:

```console
lsaca build hello.ls            # writes ./hello (hello.exe on Windows)
lsaca build hello.ls -r         # optimized release build
```

If you want to see the generated C instead of a binary, use `lsaca emit-c`. It
writes a complete C project that you can inspect, edit and build yourself:

```console
lsaca emit-c hello.ls -o hello-c
```

The directory then contains `main.c`, the runtime sources `lsaca_rt.c`,
`lsaca_rt_string.c`, `lsaca_rt_vec.c`, `lsaca_rt_fmt.c`, `lsaca_rt_map.c` and
`lsaca_rt_unicode.c`, the headers `lsaca_rt.h`, `lsaca_rt_internal.h` and
`lsaca_rt_unicode.h`, and a `CMakeLists.txt`. Very large programs are split
across several generated translation units (see
[The generated C project](#the-generated-c-project)); a small program like
`hello.ls` stays in a single `main.c`. The
project is standalone: `CMakeLists.txt` lists every generated translation unit
together with the six runtime sources, so a
plain
`cmake -S hello-c -B hello-c/build && cmake --build hello-c/build` builds it
without lsaca.

## A slightly larger tour

The following program uses a struct, an `impl` block, a `Box<T>`, an `Rc<T>`
cell, the `?` operator and a format specifier, all verified to work in 2.9.0:

```ls
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Point {
        Point { x, y }
    }

    fn manhattan(&self) -> i64 {
        self.x + self.y
    }
}

enum Shape {
    Circle(f64),
    Square(f64),
}

fn area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.0 * r * r,
        Shape::Square(s) => s * s,
    }
}

fn half(n: i64) -> Option<i64> {
    if n % 2 == 0 {
        Some(n / 2)
    } else {
        None
    }
}

fn quarter(n: i64) -> Option<i64> {
    let h = half(n)?;
    Some(h / 2)
}

fn main() {
    let p = Point::new(3, 4);
    println!("manhattan = {}", p.manhattan());

    let boxed = Box::new(String::from("on the heap"));
    println!("{}", boxed.get());

    let counter = Rc::new(0);
    let shared = counter.clone();
    shared.set(counter.get() + 1);
    println!("counter = {}", counter.get());

    println!("quarter = {:?}", quarter(12));

    println!("area = {:.2}", area(Shape::Circle(2.0)));
    println!("[{:>10}]", "right");
}
```

Output:
```text
manhattan = 7
on the heap
counter = 1
quarter = Some(3)
area = 12.00
[     right]
```

The tour already uses the ownership model added in 1.4: `Box`, `Rc`, `String`
and `Vec` are move-only, so `let shared = counter.clone()` keeps the counter usable and
`boxed.get()` reads an owned copy of the payload. Binding or passing one of those
values by value moves it; `.clone()` makes an independent second value. See
[Ownership and moves](11-ownership-and-moves.md).

## Multi-file programs and packages

Since 1.7.0 a program does not have to be one file. Modules have their own
chapter ([Modules](23-modules.md)); this is the shortest path to a working
multi-file program.

The file named on the command line is the **crate root**. A `mod math;`
declaration in it loads `math.ls` (or `math/mod.ls`) from the same directory:

```ls,tree
--- main.ls
mod math;

use math::double;

fn main() {
    println!("double: {}", double(21));
}
--- math.ls
pub fn double(value: i64) -> i64 {
    value * 2
}
```

Output:

```text
double: 42
```

`math` is a module of the root crate. The `pub fn double` in `math.ls` is
visible from the root because it is `pub`, and `use math::double;` imports it
under its own name. Run this example with `lsaca run main.ls` from a directory
containing both files.

For a project with dependencies and a package manifest, use a package instead.
`lsaca new demo` creates the skeleton of a binary package:

```console
$ lsaca new demo
lsaca: created binary package 'demo' in demo
lsaca: next: cd demo && lsaca run
$ cd demo
$ lsaca run
Hello, world!
```

```text
demo/
├── lsaca.toml
└── src/
    └── main.ls
```

By default the package name comes from the directory name, sanitized into an
identifier: `lsaca new My-Pkg` creates a package named `my_pkg`. Pass
`--name NAME` to choose a different name. An explicit name is validated rather
than rewritten, so `lsaca new --name demo_pkg renamed-dir` creates the package
`demo_pkg` in `renamed-dir`, while `--name my-app` is a usage error.

Passing `--lib` creates a library package instead. For example,
`lsaca new --lib mathlib` writes a `src/lib.ls` root instead of `src/main.ls`
and a `pub fn add` starter, so
`lsaca check` succeeds while `lsaca run` explains that a library has no entry
point:

```console
$ lsaca new --lib mathlib
lsaca: created library package 'mathlib' in mathlib
lsaca: next: cd mathlib && lsaca check
$ cd mathlib
$ lsaca check
lsaca: package 'mathlib': ok
```

With no `FILE.ls` argument, `run`, `build`, `check` and `emit-c` work on
the nearest package found walking up from the current directory, and packages
declared in `[dependencies]` are compiled together with it. See
[Packages](24-packages.md).

## How compilation works

The compiler is a classic front end followed by C code generation:

```text
source files: one root file, external modules and package dependency crates
   |
   v
lexer + parser (one AST per file) -> module tree and crate graph
   |
   v
name resolution + type checker (whole graph) -> typed IR
   |
   v
C17 code generator (main.c, split into lsaca_unit_N.c for very large programs)
   |
   v
generated C project:
    main.c (+ lsaca_unit_1.c ... lsaca_unit_N.c for very large programs)
    + lsaca_rt.c + lsaca_rt_string.c + lsaca_rt_vec.c + lsaca_rt_fmt.c
    + lsaca_rt_map.c + lsaca_rt_unicode.c + lsaca_rt.h + lsaca_rt_internal.h
    + lsaca_rt_unicode.h (+ CMakeLists.txt)
   |
   +--> direct C compiler (default) --+
   |                                  |
   +--> CMake + C compiler (--cmake) -+
                                      |
                                      v
                              native executable
```

The type checker rejects the program before any C is generated, so a program
either type-checks completely or not at all. Diagnostics are reported with the
file name, line and column of the file they belong to (the root file or any
module file), in a rustc-like layout (see
[Diagnostics](#diagnostics) below). The C runtime implements the standard
library, reference counting, the cycle collector, string/vector storage and the
panic machinery.

The **direct backend** is used by `run` and `build` by default: the compiler
writes the C sources into the build cache, invokes the C compiler for every
generated program unit and the runtime units, and links the executable itself. The generated
CMake project is still written by `emit-c`, and asking for `--cmake` makes
`run`/`build` configure and build it with CMake instead. The emitted C and the
runtime are the same either way, so the backends differ only in who drives the
compiler.

## The generated C project

`lsaca emit-c` writes plain, readable C17. The files are:

| File | Contents |
| --- | --- |
| `main.c` | Generated C for the program: one C function per lsaca `fn`, struct/enum definitions, formatting and copy/equality helpers specialized for the program's types. For a program whose emitted user code exceeds 256 KiB, most functions move to `lsaca_unit_1.c` … `lsaca_unit_N.c` (at most eight deterministic units) and `main.c` keeps the declarations and the entry point. |
| `lsaca_unit_N.c` | Additional generated translation units for very large programs; absent when the program fits in one unit. |
| `lsaca_rt.h` | Public declarations of the runtime: strings, vectors, reference counting, panic helpers, math wrappers, I/O. |
| `lsaca_rt_internal.h` | Internal declarations shared by the runtime translation units; not meant for user code. |
| `lsaca_rt.c` | Core runtime implementation: allocation and reference counting, the cycle collector, panics, and other primitives. |
| `lsaca_rt_string.c` | `String` storage, copy-on-write buffers and the string methods. |
| `lsaca_rt_vec.c` | `Vec<T>` storage, growth and element helpers. |
| `lsaca_rt_fmt.c` | Formatting machinery: `Display`/`Debug` helpers used by `print`/`println`/`format!`. |
| `lsaca_rt_map.c` | `HashMap<K, V>`: the Swiss-table layout, hashing and key helpers. |
| `lsaca_rt_unicode.c` | Unicode tables and helpers behind the character-aware `String` methods and the Rust-style `Debug` escaping; generated by `scripts/gen_unicode_tables.py`. |
| `lsaca_rt_unicode.h` | Declarations for the generated Unicode tables. |
| `CMakeLists.txt` | A complete CMake project that builds the executable (every generated translation unit plus the six runtime sources) and configures Debug/Release profiles. |

The generated project is standalone: copy the directory to another machine with
a C17 compiler (and CMake if you use the CMake project) and it builds without
lsaca. The project name in `CMakeLists.txt` is derived from the source file name.

### Build profiles

Both backends compile the same C with the same profile defines:

| Profile | Compiler flags | lsaca behavior |
| --- | --- | --- |
| Debug (default) | `-g -O0 -DLSACA_DEBUG` | Integer overflow, division by zero, shift overflow, out-of-bounds indexing and `unwrap` failures are checked and panic with a source location. |
| Release | `-O2 -DNDEBUG` | Integer arithmetic wraps (two's complement), matching Rust's release mode; out-of-bounds and `unwrap` checks remain. |

`lsaca run` and `lsaca build` use the Debug profile unless you pass
`-r`/`--release`. The direct backend applies these flags to its compiler
invocations; the emitted `CMakeLists.txt` applies them through the CMake build
type.

Leak tracking is compiled in with the rest of the Debug checks
(`-DLSACA_DEBUG`), so a normal Debug build reports leaked allocations when the
program shuts down. The `LSACA_DEBUG_RC=1` environment variable is read by the
*compiler* at build time, not by the program: it adds `-DLSACA_DEBUG_RC` to the
C compilation, which enables the same tracking in every profile - including
Release builds (`LSACA_DEBUG_RC=1 lsaca build -r hello.ls`) - and changes the
build-cache key, so the program is rebuilt. When you build an emitted project
through CMake you can also pass `-DLSACA_DEBUG_RC=ON` at configure time (see
[Memory model](05-memory-model.md)).

The same generated C compiles with `-DLSACA_DEBUG` (checked) or without it
(wrapping arithmetic); there is no separate code path per profile, only the
runtime defines.

## Command-line interface

`lsaca` takes one command. The compile commands `run`, `build`, `emit-c` and
`check` take an optional `FILE.ls`; with no file they operate on the nearest
package. `test` also operates on the nearest package and takes no file. `fmt`
takes an optional file or directory; with no path it works on the nearest
package.

| Command | Description |
| --- | --- |
| `lsaca run [FILE.ls] [-- args...]` | Compile, build (using the build cache) and run the program. Arguments after `--` are passed to the program and visible through `args()`. |
| `lsaca build [FILE.ls] [--all-targets]` | Compile and build a native executable in the output directory (default: next to the source). With `--all-targets`, also build every top-level `tests/*.ls` program without running it; needs a binary package. |
| `lsaca emit-c [FILE.ls]` | Write the generated C project only; do not compile or link it. |
| `lsaca check [FILE.ls] [--all-targets]` | Run the front end only: module loading, lexing, parsing, name resolution and type checking. Fast; useful in editors and CI. With `--all-targets`, check the package root and every top-level `tests/*.ls` program without building. |
| `lsaca test [OPTIONS]` | Run every top-level `tests/*.ls` program of the nearest package; `--filter`, `--exact` and `--skip` select tests, and `--no-run` compiles and builds them without running. Each test is an ordinary program with `fn main`; see [Running tests](#running-tests). |
| `lsaca fmt [PATH] [--check] [--stdout]` | Rewrite one source file with canonical indentation and whitespace, or format every `.ls` module of a package when `PATH` is a directory (or omitted inside a package). `--check` reports files that would change; `--stdout` prints one file. See [Formatting source files](#formatting-source-files). |
| `lsaca new [--lib] [--name NAME] <DIR>` | Create a package in `DIR`: an `lsaca.toml` manifest plus a hello-world `src/main.ls` (binary) or a `pub fn add` starter `src/lib.ls` (`--lib`). `DIR` must not exist yet or must be empty. The package name defaults to the directory name made into an identifier; `--name` sets it explicitly. |
| `lsaca init [--lib] [--name NAME] [DIR]` | Set up a package in an existing directory (default: the current directory). It writes the same manifest and source as `new`, and refuses to overwrite an existing `lsaca.toml`, `src/main.ls` or `src/lib.ls`. |
| `lsaca add <NAME> --path <DIR>` | Add a path dependency to the nearest `lsaca.toml`. `NAME` must match the dependency package's own name, because imports use that name; `DIR` must be an existing library package containing `lsaca.toml` and `src/lib.ls`. The path is stored relative to the manifest, comments are preserved, and an existing name is accepted only when it points at the same directory. |
| `lsaca remove <NAME>` | Remove the named path dependency from the nearest `lsaca.toml`. Only that declaration line is deleted; comments, blank lines and other entries stay. |
| `lsaca tree [--depth N]` | Print the resolved package dependency tree of the nearest package: name, version and directory relative to the root package for every package in the graph. `--depth N` stops after N levels below the root (`0` prints only the root); nothing is built or changed. |
| `lsaca clean [-v]` | Remove the compiler build cache for this machine. Only sixteen-digit hexadecimal cache entries are removed; unrelated files are left alone, and the runtime object cache is not touched. |
| `lsaca version` | Print the compiler version. |
| `lsaca help [COMMAND]` | Print the help overview, or a focused page for one command. `lsaca <COMMAND> --help` prints the same page. |
| `lsaca doc [--print]` | Open the published tutorial, language reference and standard library in the browser. `--print` prints the URL without opening it. |

Options:

| Option | Meaning |
| --- | --- |
| `-r`, `--release` | Build with optimizations and wrapping integer arithmetic. |
| `-o`, `--out-dir <DIR>` | Output directory for `build` and `emit-c`. |
| `--lib` | (new, init) Create a library package with `src/lib.ls` instead of a binary package with `src/main.ls`. |
| `--name NAME` | (new, init) Set the package name explicitly. The name is validated, not rewritten; it must use lowercase ASCII letters, digits and `_`, and cannot be a keyword or `std`. |
| `--path DIR` | (add) Directory of the dependency package; it must already exist and contain `lsaca.toml` and `src/lib.ls`. |
| `--depth N` | (tree) Stop after N levels of dependencies below the root package; `0` prints only the root. The default is unlimited. |
| `-v`, `--verbose` | Print the commands executed by the build (the C compiler invocations, or CMake when `--cmake` is used). |
| `--keep` | Print the temporary build-tree location instead of deleting it. |
| `--cmake` | Build through the generated CMake project instead of the built-in direct C compiler backend. Requires CMake 3.16+ and a generator (Ninja or MinGW Makefiles). |
| `--filter <SUBSTRING>` | (test) Only include tests whose file stem contains `SUBSTRING`. With `--exact`, the whole stem must match. |
| `--exact` | (test) Make `--filter` match the whole file stem instead of a substring; no effect without `--filter`. |
| `--skip <SUBSTRING>` | (test) Exclude tests whose file stem contains `SUBSTRING`; may be repeated. |
| `--list` | (test) List the matching tests without compiling or running them. |
| `--no-run` | (test) Compile and build every selected test without running it; report each as `compiled`. |
| `--all-targets` | (check, build) Apply the command to the package root and every top-level `tests/*.ls` program. Requires a package, not a `FILE.ls`; for `build`, the package must be a binary package. |
| `-h`, `--help` | Print the help text. |

In **file mode** the compile commands take one `FILE.ls` and ignore any
manifest. In **package mode** (no `FILE.ls`) they find the nearest
`lsaca.toml` by walking up from the current directory, and every package in
its dependency graph is checked and compiled together. A command that needs a
package but finds no manifest exits with code `2` and
`lsaca: no lsaca.toml found in this directory or any parent directory`.
`lsaca new [--lib] [--name NAME]` is the only command that always needs an
explicit directory;
`lsaca init [--lib] [DIR]` adopts an existing directory (the current one by
default). Both accept `--name NAME` to override the name derived from the
directory.
`lsaca add <NAME> --path DIR` records a path dependency in the nearest
manifest, and `lsaca remove <NAME>` deletes that declaration again. They edit
only `lsaca.toml`: comments and other entries are preserved, the path is
written relative to the manifest, and adding a declared name succeeds only when
it already points at the same directory. `NAME` must match the dependency
package's own name, because imports use the package name and lsaca has no
rename syntax; the dependency must be a library package with `src/lib.ls`.
lsaca supports path dependencies only, so there is no registry, version or git
form to add.

`lsaca tree` prints the resolved dependency tree of the nearest package. Each
line shows the package name, its version and its directory relative to the root
package; dependencies appear in manifest declaration order, and a package
reached through several paths is expanded once and marked `(*)` afterwards. It
reads the manifests only and does not build or modify anything. `--depth N`
stops after N levels below the root package: `--depth 0` prints only the root,
`--depth 1` prints its direct dependencies, and the default is unlimited. A
missing, non-numeric or repeated depth exits with code `2`.

The complete help text of version 2.9.0:

```console
lsaca 2.9.0 - a small statically typed language with an ORC memory model

USAGE:
    lsaca <COMMAND> [OPTIONS] [FILE.ls]

COMMANDS:
    run [FILE.ls] [-- args...]   compile, build (cached) and run the program
    build [FILE.ls]              compile and build a native executable
    emit-c [FILE.ls]             write the generated C project only
    check [FILE.ls]              run the front end and report diagnostics
    test [OPTIONS]               run the package's tests (or compile with --no-run)
    fmt [FILE.ls|DIR] [--check]  format one file or every module of a package
    new [--lib] <DIR>            create a new package (binary by default)
    init [--lib] [DIR]           set up a package in an existing directory
    add <NAME> --path <DIR>      add a path dependency to the package manifest
    remove <NAME>                remove a dependency from the package manifest
    tree                         print the package dependency tree
    clean                        remove the compiler build cache
    doc                          open the language documentation
    version                      print the compiler version
    help [COMMAND]               print this overview or one command's help

Run 'lsaca help <COMMAND>' or 'lsaca <COMMAND> --help' for a focused page.

When no FILE.ls is given, run/build/emit-c/check operate on the package whose
lsaca.toml is the nearest one walking up from the current directory. Package
dependencies declared in [dependencies] with a path are compiled together.

'lsaca test' runs every top-level tests/*.ls program of the package found from
the current directory. A test is an ordinary program with fn main(); it exits
successfully when main returns normally, and fails when it panics or exits
with a non-zero status. Test programs may import the package and its
dependencies. --filter narrows by substring, --exact makes it match the whole
file stem, --skip drops matching tests, and --no-run compiles and builds every
selected test without executing it.

'lsaca check --all-targets' type-checks and 'lsaca build --all-targets' builds
the package root and every top-level tests/*.ls program.

'lsaca new' and 'lsaca init' derive the package name from the directory name;
--name NAME sets it explicitly instead and must be a valid package name.

'lsaca add' adds a path dependency to the nearest lsaca.toml. NAME must match
the dependency package's own name, which is also the name imports use, and
--path points at an existing library package directory. 'lsaca remove' deletes
that declaration again. Both commands edit only the manifest and preserve its
comments and other entries. 'lsaca tree' prints the resolved dependency tree
without building or changing anything.

'lsaca fmt' formats a single file, or - when given a directory (or no path at
all inside a package) - every module file under that package's src directory.

OPTIONS:
    -r, --release                build with optimizations and wrapping arithmetic
    -o, --out-dir <DIR>          output directory for 'build' and 'emit-c'
    -v, --verbose                print the commands executed by the build
        --keep                   print the temporary build tree location
        --cmake                  build via the generated CMake project instead
                                 of the built-in direct C compiler back end
        --stdout                 (fmt) print the formatted file instead of writing it
    -h, --help                   print this help

EXIT CODES:
    0   success
    1   compile, build or test error
    2   command line usage error
    101 a panic inside the compiled program (propagated from the child)
```

Running `lsaca` with no arguments prints the same help and exits with code
`2`, because a command is required. An unknown command prints a short error to
stderr, suggests `lsaca help`, and also exits with `2`. A flag that only
applies to the build commands is accepted only by the commands that build:
`--cmake` is valid for `run` and `build`; `lsaca check --cmake hello.ls`
and `lsaca emit-c --cmake hello.ls` fail with
`lsaca: unknown option '--cmake' for 'lsaca check'` (respectively
`'--cmake' for 'lsaca emit-c'`) and exit with `2`. `version` takes no arguments;
`help` takes at most one command name and no options. `lsaca version --cmake`
and `lsaca help --cmake` fail with
`lsaca: unexpected argument '--cmake' for 'lsaca version'` (respectively
`'--cmake' for 'lsaca help'`) and exit with `2`. A bare argument that ends in
`.ls` is treated as `lsaca run <file>`; `lsaca new` takes exactly one directory
plus the optional `--lib` and `--name`, while `lsaca init` takes an optional
directory plus the same two options.
`lsaca help <COMMAND>` and `lsaca <COMMAND> --help` print the focused page for
that command; an unknown command exits with `2`. `lsaca doc` opens the
published documentation site in the default browser, and `lsaca doc --print`
prints its URL without opening anything. That is useful over SSH, in scripts,
or when no browser is installed. The URL points at the tutorial, language
reference and standard library published from this repository.
`lsaca check --all-targets` type-checks and `lsaca build --all-targets` builds
the package root and every top-level test in one invocation. `--all-targets` is
accepted only by `check` and `build`; the other commands reject it
(`lsaca: unknown option '--all-targets' for 'lsaca run'`), and passing a source
file with it is a usage error.

### Running tests

`lsaca test` runs the executable test programs of the nearest package. It
looks for top-level `tests/*.ls` files, sorts them by file name, compiles each
one as its own binary, and runs it. A test is not a special kind of item: it is
an ordinary program with a `fn main`, so the language needs no `#[test]`
attribute, test crate or test-only macro. The package's own crate and its path
dependencies are importable, but only through their public items, exactly as in
a normal dependent package.

```text
demo/
├── lsaca.toml
├── src/
│   └── lib.ls
└── tests/
    ├── math.ls
    └── strings.ls
```

`tests/math.ls` might be:

```text
use demo::double;

fn main() {
    assert_eq!(double(21), 42);
}
```

Running the package's tests prints one line per test and a summary:

```console
$ lsaca test
running 2 tests

test test_math ... ok
test test_strings ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 filtered out
```

To check that every test compiles and builds without executing it, pass
`--no-run`. The per-test line says `compiled`, and the summary counts compiled
tests:

```console
$ lsaca test --no-run
compiling 2 tests

test test_math ... compiled
test test_strings ... compiled

test result: ok. 2 compiled; 0 failed; 0 ignored; 0 filtered out
```

To type-check the package root and every test without building or running
anything, use `lsaca check --all-targets`. It reports each target separately
and continues after a failure, so one run shows every broken target:

```console
$ lsaca check --all-targets
lsaca: package 'demo': ok
lsaca: test 'tests/math.ls': ok
lsaca: test 'tests/strings.ls': ok
lsaca: checked 3 targets: ok
```

A failing target prints its diagnostics and `lsaca: test 'tests/bad.ls':
FAILED`, the run continues with the remaining targets, and the final summary
says how many failed; the command exits with `1`. The root package is always
the first target. `--all-targets` needs a package, not a `FILE.ls`: `lsaca
check --all-targets hello.ls` exits with `2` and explains that it checks every
target of a package.

`lsaca build --all-targets` performs the build half of the same walk: it builds
the package executable, then compiles and builds each test as its own binary
without running it. It reports one line per target and continues after a
failure, so one invocation shows every target that does not build:

```console
$ lsaca build --all-targets
lsaca: built demo.exe
lsaca: test 'tests/math.ls': ok
lsaca: test 'tests/strings.ls': ok
lsaca: built 3 targets: ok
```

A failing target prints its diagnostics and `lsaca: test 'tests/bad.ls':
FAILED`, the remaining targets are still built, and the final summary reports
the failures; the command exits with `1`. The package executable is written to
the output directory (`-o`); test binaries stay in the build cache, and `-r`,
`-v` and `--keep` apply to both. Test binaries built here are reused by a later
`lsaca test`. Like `lsaca build`, `--all-targets` needs a binary package with
`src/main.ls`; a library package has no executable root, so use `lsaca test
--no-run` to build only its tests.

A test passes when the process exits with status `0`; a panic (`assert!`,
`assert_eq!`, `unwrap` on `None`) or any non-zero exit status fails it.
Captured standard output and standard error are printed only for a failing
test. A compile or build error in a test is a test failure too, and the whole
command exits with `1`. The command exits with `0` when every selected test
passes (or, with `--no-run`, when every selected test compiles and builds),
including when the package has no `tests` directory; it exits with `2` when
there is no package.

Only files directly under `tests/` are discovered; subdirectories are ignored.
The test's name is `test_` plus the file stem, with characters outside ASCII
letters, digits and `_` replaced by `_`; each test runs in its own process.
`--filter <SUBSTRING>` selects tests whose file stem contains the substring and
`--exact` requires the whole stem to match it. `--skip <SUBSTRING>` excludes
matching tests and may be repeated. Tests removed by either option are counted
as filtered out, even when both match the same test. `--list` prints the final
selection without compiling it, `--no-run` compiles and builds the selected
tests without running them, and `-r`/`--release`,
`-v`/`--verbose` and `--keep` have the same meaning as for `lsaca build`.

### Formatting source files

`lsaca fmt` rewrites source files with a canonical layout. It is deliberately
conservative: it normalizes indentation and whitespace, but never reflows tokens,
merges or splits lines, or changes the spaces *inside* an expression.

* Each nesting level is indented with four spaces. A line whose first token is a
  closing delimiter (`}`, `)` or `]`) is dedented one level, and a continuation
  line that begins with `.` (a method chain) is indented one level deeper than
  the line it continues.
* Trailing whitespace is removed from every line, CRLF line endings become LF,
  runs of blank lines collapse to one blank line, and the file ends with exactly
  one newline. Comments are preserved.
* A file with syntax errors is never rewritten: the parser reports its
  diagnostics, the command exits with code `1` and the final line is
  `lsaca: <file>: could not be formatted due to previous error(s)`.
* Formatting is idempotent: running `lsaca fmt` on a canonical file changes
  nothing.

For example, this file:

```text
fn main() {
      let x=1;
   let value = vec![1, 2, 3]
      .len();
}
```

becomes:

```text
fn main() {
    let x=1;
    let value = vec![1, 2, 3]
        .len();
}
```

Note that `x=1` keeps its token spacing: the formatter only aligns lines and
their indentation.

#### One file or a whole package

The optional `PATH` selects the mode:

* **Single-file mode.** If `PATH` names a file, only that file is formatted.
  This is the mode to use for an editor save hook. `--stdout` is available
  here: it prints the formatted source to standard output and leaves the file
  untouched.
* **Package mode.** If `PATH` names a directory, or is omitted, `lsaca fmt`
  searches that directory and its ancestors for the nearest `lsaca.toml` and
  formats every `.ls` file under the package's `src` directory, in sorted
  path order. Every module is validated before anything is written, so a syntax
  error in one file leaves the whole package untouched and the command exits
  with code `1` and `<package>: could not be formatted due to previous error(s)`.
  After a successful write it prints
  `lsaca: formatted N file(s) in <relative-package-dir>`.

Package mode needs a package: if no `lsaca.toml` is found, the command is a
usage error (exit code `2`) and reports
`'lsaca fmt' needs a file or a directory inside a package: no lsaca.toml found in <target> or its ancestors`.
An empty package (no `.ls` files under `src`) is a failure (exit code `1`)
with `no .ls source files found under <src>`.

Two flags control what happens:

* `--check` writes nothing. In single-file mode it prints
  `lsaca: would format <file>` to stderr and exits with code `1` when the file
  would change; an already canonical file exits with `0`. In package mode it
  prints one `lsaca: would format <relative-path>` line per unformatted file,
  with forward-slash relative paths, and exits with code `1` if the list is not
  empty.
* `--stdout` prints the formatted source to standard output and leaves the file
  untouched. It is single-file only: combining it with a directory, or with
  `--check`, is a usage error (exit code `2`).

`--check` and `--stdout` cannot be combined. The formatter is part of the
compiler binary, so no separate tool is installed.


## Exit codes

The CLI and the compiled programs share a small, predictable set of exit codes:

| Code | Produced by | Meaning |
| --- | --- | --- |
| `0` | CLI / program | Success. |
| `1` | CLI | A compile, build or test error (diagnostics were printed). |
| `2` | CLI | Command line usage error: missing command, unknown command, missing file argument, unknown option, or no package manifest found in package mode. |
| `101` | program | The program panicked. `lsaca run` propagates the child's status, so the CLI also exits 101. |
| other | program | Whatever the program passes to `exit(n)`, or returns on a normal path. |

A program that reaches the end of `main` exits `0`. Calling `exit(0)` exits
immediately with `0`; calling `exit(7)` exits with `7` and skips the rest of
the program, including reference-count releases and the leak report (see
[Memory model](05-memory-model.md)).

## Diagnostics

Front-end errors are printed to stderr in a rustc-like format: a severity and
error code, a message, the source line with a `-->` location and a `^^^^`
underline, optional notes, and a final summary line naming the file. A program
with errors is never compiled. For example:

```ls,compile-fail
fn main() {
    let answer: i64 = "forty-two";
    println!("{}", answer);
}
```

Error:
```text
error[E0308]: mismatched types
  --> example-04.ls:2:23
   |
 2 |     let answer: i64 = "forty-two";
   |                       ^^^^^^^^^^^
   = note: expected i64, found String

lsaca: example-04.ls: could not compile example-04.ls due to previous error(s)
```