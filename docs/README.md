# lsaca documentation

lsaca is a small, statically typed programming language with Rust-like syntax.
You write `fn`s, `struct`s, `enum`s, `impl` blocks, generics, traits, pattern
matches and closures; the compiler checks the program and translates it to
portable C17. A small C runtime provides the memory management machinery, and
the compiler builds the generated C itself with the system C compiler, so the
result is a normal native executable. CMake is optional: pass `--cmake` to
build through the emitted CMake project instead.

This documentation set is the reference for the language as of version 3.0.0.
It has two entry points for learning the language: a hands-on
[tutorial](tutorial/README.md) that teaches the language in order, and a
[language reference](language/README.md) that states every rule. The reference is
the authority; the tutorial is the guided path. For contributing, the
[development handbook](development/README.md) covers setup, quality gates,
architecture and the release process. Every runnable example on these pages has
been executed against the compiler by the documentation gates.

## Start here

| If you want to... | Read |
| --- | --- |
| Learn lsaca from the beginning | [The lsaca tutorial](tutorial/README.md) |
| Install the compiler and run one file | [Getting started](language/01-getting-started.md) |
| Open this documentation from a terminal | `lsaca doc`, or `lsaca doc --print` |
| Look up a rule or a diagnostic | [The language reference](language/README.md) |
| Browse the standard library API | [Standard library reference](stdlib/README.md) |
| Know what is missing and why | [Known limitations](language/limitations.md) and [Deviations from Rust](language/deviations.md) |
| See what changed in each release | [Release history](releases.md) |
| Contribute code, tests or documentation | [Development handbook](development/README.md) |

A first taste:

```ls
fn half(n: i64) -> Option<i64> {
    if n % 2 == 0 { Some(n / 2) } else { None }
}

fn quarter(n: i64) -> Option<i64> {
    Some(half(half(n)?)?)
}

fn main() {
    println!("{:?} {:?}", quarter(8), quarter(6));
    println!("hello, {}", String::from("world"));
}
```

Output:

```text
Some(2) None
hello, world
```

The `?` operator returns early from `quarter` when `half` returns `None`. The
[ownership chapter](tutorial/04-understanding-ownership.md) explains why
`String::from` allocates and why the value moves into `println!`.

## Why lsaca?

* **Learn and write quickly.** Familiar declarations, expressions and control
  flow, ownership with moves and `Drop`, automatically derived
  `Copy`/`Clone`, generics, traits, iterators and `HashMap`. The surface is
  deliberately small, reference fields do not require lifetime annotations, and
  the tutorial goes from the first program to a real command-line program
  without sending the reader to third-party material.
* **Performance without anxiety.** The compiler emits readable C17 plus a
  vendored runtime and links it with the system C compiler. There is no VM, no
  tracing GC and no stop-the-world pause; ORC frees acyclic data deterministically
  and the 3.0.0 matrix runs at a median of 1.23x C. Performance is measured every
  release and guarded against regressions.
* **A standard library that is rich and convenient.** Strings and Unicode, collections,
  iterators, errors, formatting, file and path IO, environment and process
  control, networking, time and math are part of the language distribution.
  Ordinary tools should not need a third-party package; there is no registry by
  design, and a missing common facility is a standard-library gap to fix.
* **Honest limits.** Features that do not exist are listed with workarounds
  rather than emulated silently. Each release has a frozen contract, and the
  documentation gates execute the examples on these pages. This is the
  engineering discipline behind the goals, not a fourth goal.

The [design goals](development/design-goals.md) explain the order of these
priorities, what they cost, and what lsaca deliberately does not optimize for.

## Documentation map

### Learn

* [The lsaca tutorial](tutorial/README.md) — twelve chapters from the first
  program to a complete word-count application, each with runnable examples, an
  lsaca-versus-Rust section and a migration checklist, plus a [difference
  matrix](tutorial/appendix-a-rust-difference-matrix.md).
* [Getting started](language/01-getting-started.md) — the short version:
  requirements, build, run, packages, build profiles and exit codes.

### Reference

* [Language reference](language/README.md) — all 32 chapters, including the
  complete grammar, indexed by topic.
* [Standard library reference](stdlib/README.md) — each module, type and API,
  with the release that added it.
* [Error codes](language/31-error-codes.md) — every diagnostic code (`E0xxx`)
  and the compiler phase that raises it.
* [Status traceability](status-traceability.md) — which claim is checked by
  which test or gate.

### Project

* [Release history](releases.md) — what each 2.x and 3.x release added.
* [Roadmap](language/16-roadmap.md) — release contracts, process and the
  direction after 3.0.
* [Benchmarks](language/21-benchmarks.md) — compile-time and runtime numbers
  against C and other languages.
* [Known limitations](language/limitations.md) — verified gaps, with
  workarounds and the release that is expected to close them.
* [Deviations from Rust](language/deviations.md) — the deliberate, numbered
  design differences.
* [Development handbook](development/README.md) — contributor setup, quality
  gates, architecture, contribution recipes and review expectations.
* [Design goals](development/design-goals.md) — the three user-facing goals,
  in order, and the engineering discipline that keeps them honest.
* [v3.0 subtraction audit](development/subtraction-audit-3.0.md) — what the
  3.0 release removed, what replaced it, and what it retained.
* [Architecture decisions](../adr/README.md) — decisions that outlive one
  release, including v3.0's single-threaded contract and the v3.1 concurrency
  model.

## Building the compiler

These pages document the *language*. For build requirements, the repository
layout, the C toolchain details, environment variables and troubleshooting, see
the [project README](../README.md). The short version:

```console
cargo build --release
./target/release/lsaca run examples/hello.ls
```

The binary is a single executable. It needs a C17 compiler at run time and
nothing else; CMake 3.16 or newer is only needed if you pass `--cmake`. The
compiler itself has no dependencies beyond the Rust standard library. Building
the compiler also embeds the standard library, so the compiler binary contains
the `std` crate's source.

## Conventions used on these pages

* Runnable examples appear in `ls` code blocks. Unless marked otherwise the
  block is a complete program; the `text` block below it is the exact output
  observed when the program was compiled and run.
* Blocks marked `compile-fail` show a program the front end rejects, followed
  by the exact diagnostic text. Blocks marked `panic` show a program that
  compiles but panics at run time.
* A multi-file program is shown in one block marked `tree`: the block body is a
  file tree, each file introduced by a `--- relative/path` line, and `main.ls`
  at the root is the entry file. A block marked `tree,package=DIR` is a package
  tree whose manifest is `DIR/lsaca.toml`; it is compiled and run in package
  mode from inside `DIR`. Both forms follow the same `Output:`/`Error:`
  convention as single-file examples.
* A block marked `check` runs `lsaca check` instead of `lsaca run`: it shows
  the front end output for a program that is expected to be accepted.
* Syntax-only fragments and the grammar use `rust` or `ebnf` blocks; shell
  sessions use `console` blocks. These are not executable examples.
* "Debug build" means the default profile used when `-r`/`--release` is absent:
  the C is compiled with `-g -O0 -DLSACA_DEBUG`, which enables checked integer
  arithmetic and extra run-time checks. "Release build" means `-O2 -DNDEBUG`,
  with wrapping integer arithmetic. The two backends (direct and CMake) use the
  same flags.

## License

lsaca is distributed under the Apache-2.0 license; see the repository for the
full text.
