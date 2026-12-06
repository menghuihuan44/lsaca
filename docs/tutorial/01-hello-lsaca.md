# 1. Hello, lsaca

This chapter gets you from nothing to a running program, then shows the shape of
a real lsaca project. It is deliberately short: the goal is to have a compiler,
an editor and a terminal working together before the language gets interesting.

## Install the compiler

lsaca is a Rust workspace with no third-party dependencies. Build the release
binary from the repository root:

```console
cargo build --release
./target/release/lsaca version
```

On Windows the binary is `target\release\lsaca.exe`. The output looks like
`lsaca 2.8.0`; the exact patch version is the one you built.

You also need a C17 compiler, because lsaca translates programs to C and then
invokes the system C compiler. GCC and Clang both work. On Windows the supported
configuration is the MSYS2 UCRT64 GCC toolchain. CMake is not needed, but
`lsaca` can use it if you pass `--cmake`.

If you only want to try the language, put the built binary somewhere on your
`PATH` and check it:

```console
lsaca version
```

## Your first program

Create a file named `hello.ls`:

```ls
fn main() {
    println!("hello, world!");
}
```

Output:

```text
hello, world!
```

Run it with one command:

```console
lsaca run hello.ls
```

`lsaca run` does four things in order: it parses and type-checks the file, emits
a self-contained C project, builds that project with the system C compiler, and
runs the resulting native executable. The output executable is cached, so the
second run of the same program reuses the build.

There is no separate link step, no virtual machine and no interpreter. A
released lsaca program is an ordinary native binary that you can ship without
the compiler.

## The shape of a program

Every lsaca program has an entry point named `main` that takes no parameters
and returns nothing:

```ls
fn main() {
    println!("hello, world!");
}
```

Output:

```text
hello, world!
```

`fn` declares a function. The body is a block, and statements inside it end with
`;`. `println!` is a macro, which is why it has the trailing `!`; it writes a
line to standard output and adds a newline.

Functions can take parameters and return values. A `&str` is borrowed text, the
type lsaca uses for a string that the function does not own:

```ls
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn main() {
    greet("world");

    let name = String::from("lsaca");
    greet(name.as_str());
}
```

Output:

```text
Hello, world!
Hello, lsaca!
```

A string literal like `"world"` is a static `&str` here because the parameter
expects one. An owned `String` is converted with `.as_str()` instead of being
moved or silently coerced. Chapter 4 explains why that distinction exists and
how it differs from Rust.

## A package

A single file is enough for a small program, but real work is organized as a
package. A package is a directory with a manifest named `lsaca.toml` and a
`src` directory. This example is a complete package:

```ls,tree,package=hello_app
--- hello_app/lsaca.toml
[package]
name = "hello_app"
version = "0.1.0"
--- hello_app/src/main.ls
fn main() {
    println!("Hello from a package!");
}
```

Output:

```text
Hello from a package!
```

Create the same skeleton with:

```console
lsaca new hello_app
cd hello_app
lsaca run
```

`lsaca new` writes the manifest and `src/main.ls`, then prints the next command
to run. It refuses to overwrite a directory that already exists and is not
empty.

The manifest is deliberately small. `[package]` currently has `name` and
`version`; a library package uses `src/lib.ls` as its root instead of
`src/main.ls`. Dependencies, when you need them, are relative paths:

```text
[dependencies]
util = { path = "../util" }
```

There is no registry, no lockfile and no workspace section yet. [Packages](../language/24-packages.md) documents the manifest and
the resolver in full.

## Commands you will use

| Command | What it does |
| --- | --- |
| `lsaca run FILE.ls` | Check, build and run one file. With no file, run the nearest package. |
| `lsaca build FILE.ls` | Build a native executable next to the source (or in `-o DIR`). |
| `lsaca check FILE.ls` | Run the front end only and report diagnostics. |
| `lsaca emit-c FILE.ls` | Write the generated C project without building it. |
| `lsaca fmt FILE.ls` | Format one file, or every module of a package. |
| `lsaca new [--lib] [--name NAME] DIR` | Create a binary package, or a library package with `--lib`; `--name` sets the package name explicitly. |
| `lsaca version` | Print the compiler version. |

`lsaca run` and `lsaca build` accept `-r` (or `--release`) for an optimized
build and `-o DIR` to choose the output directory. `lsaca run` accepts program
arguments after `--`:

```console
lsaca run tool.ls -- --verbose input.txt
```

Exit codes are part of the interface: `0` means success, `1` means a compile or
build error, `2` means a command-line usage error, and `101` means the compiled
program panicked.

## Formatting and diagnostics

Formatting is built in; there is no separate formatter binary to install:

```console
lsaca fmt hello.ls
lsaca fmt hello.ls --check
```

`--check` changes nothing and exits non-zero when the file is not formatted, so
it works in a pre-commit hook. `--stdout` prints the formatted text instead of
writing the file.

Diagnostics use rustc-style codes and spans. A type error points at the
offending expression and usually carries a note that explains the fix; chapter
4 shows several ownership errors in context.

## lsaca and Rust

Rust's first chapter is about `cargo new`, `cargo run` and `Cargo.toml`. The
language surface here is almost identical, but the toolchain is deliberately one
binary.

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Entry point | `fn main()` | `fn main()` | **Same.** |
| Printing | `println!("...");` | `println!("...");` | **Same.** |
| Build tool | `rustc` plus `cargo` | The single `lsaca` command | **Tooling.** There is no separate package manager: compilation, packages, formatting and the build cache are subcommands of one executable. |
| Create a package | `cargo new name` | `lsaca new name` | **Tooling.** The generated layout is similar: a manifest plus `src/main.ls` (or `src/lib.ls`). |
| Manifest | `Cargo.toml`, `Cargo.lock` | `lsaca.toml`; no lockfile | **Design tradeoff.** The manifest is a strict TOML subset with only `[package]` and path `[dependencies]`. A lockfile would only make sense with a registry. |
| Dependencies | crates.io and git dependencies | Path dependencies only | **Not implemented yet.** There is no registry client or network fetch; see [Packages](../language/24-packages.md). |
| Profiles | `cargo build --release`, profile tables | `--release` / `-r` | **Design tradeoff.** Two fixed profiles (debug and release) cover the supported use cases; custom profile tables are not part of the manifest. |
| Edition | `edition = "2024"` | No edition field | **Design tradeoff.** There is one language version; a package does not select a grammar. |
| Formatter | `cargo fmt` / `rustfmt` | `lsaca fmt` | **Tooling.** The formatter is part of the compiler binary and understands package modules. |
| Back end | LLVM | Generated C17 plus a small runtime | **Different model.** The C output is readable and can be built or embedded without the compiler; this is the reason the project exists, not an implementation shortcut. |

The most important practical difference for a Rust programmer is that
`lsaca run` replaces `cargo run`, and `lsaca build -r` replaces
`cargo build --release`. Everything else in this chapter is close enough that
your fingers will type the right thing after a day.

### Migrating from Rust

* Replace the Cargo trio with `lsaca new`, `lsaca run` and `lsaca build`;
  `lsaca run -r` and `lsaca build -r` are the release pair.
* Expect one `lsaca.toml` and no `Cargo.lock`: the manifest holds the
  package name, version and path dependencies only.
* Use `lsaca fmt` instead of `cargo fmt`; the formatter is part of the
  same binary, not a separate `rustfmt` installation.

## Summary

* `lsaca run hello.ls` compiles, builds and runs a single file.
* A package is `lsaca.toml` plus `src/main.ls` (binary) or `src/lib.ls`
  (library).
* The compiler emits C17 and invokes the system C compiler; the result is a
  native executable.
* `check`, `build`, `emit-c`, `fmt` and `new` are the commands you will use
  most.
* lsaca has no Cargo, no registry and no lockfile; dependencies are relative
  paths.

## Exercises

1. Change `hello.ls` to print three lines, then run `lsaca check` and
   `lsaca build`.
2. Create a package with `lsaca new greeting`, change its `src/main.ls`, and run
   it with no file argument from inside the package.
3. Run `lsaca emit-c hello.ls` and open `main.c`. Find the C function that
   corresponds to `main`.
4. Deliberately delete a closing brace and run `lsaca check`. Read the span and
   the note; then fix it.

Next: [2. A guessing game](02-guessing-game.md).
