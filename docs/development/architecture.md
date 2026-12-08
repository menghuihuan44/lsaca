# Architecture

This page is a map for contributors. It explains the compilation pipeline, the
crate layout, where a change belongs, and how the test layers fit together. It
does not replace the rustdoc; it tells you which module to open first.

## The pipeline

```text
source files
   |
   v
lexer -> parser/ast -> module + package loader
   |
   v
typeck: name resolution, inference, checking, lowering to HIR
   |
   +-> borrow checker (HIR)
   +-> move checker (HIR)
   |
   v
codegen: main.c + per-unit C + lsaca_rt.* + CMakeLists.txt
   |
   v
driver: system C compiler -> native executable
```

The compiler library is [crates/lsaca/src/lib.rs](../../crates/lsaca/src/lib.rs). It
is `#![forbid(unsafe_code)]` and has no third-party dependencies. The CLI
crate, [crates/lsaca-cli/src/main.rs](../../crates/lsaca-cli/src/main.rs), parses
arguments, resolves the project, and calls the driver. `lsaca fmt` is a
source-formatting tool and is not part of the compile pipeline.

The type checker lowers accepted programs to HIR and then runs
`crate::borrow::check` followed by `crate::moveck::check` in
[crates/lsaca/src/typeck/mod.rs](../../crates/lsaca/src/typeck/mod.rs). The borrow
checker proves that references do not outlive their referents; ORC makes the
memory safe even if a reference is stale, so the checker's job is to reject
programs whose behaviour would be surprising, not to prevent a use-after-free
in generated C. The move checker enforces ownership and initialization.

## The crates

| Path | Responsibility |
| --- | --- |
| `crates/lsaca/src/lexer.rs` | Tokens, spans, string and numeric literals. |
| `crates/lsaca/src/parser/` | Recursive-descent parser, AST, grammar errors. |
| `crates/lsaca/src/ast.rs` | Syntax tree shared by the parser and the name resolver. |
| `crates/lsaca/src/package.rs` | `lsaca.toml`, path dependencies, package graph. |
| `crates/lsaca/src/typeck/` | Resolution, inference, type rules, HIR lowering, iterators, HashMap, trait objects, slices, patterns, generics. |
| `crates/lsaca/src/hir.rs` | The typed intermediate representation consumed by the checkers and codegen. |
| `crates/lsaca/src/borrow.rs` | Loan tracking and borrow diagnostics (E0499, E0502, E0505, E0506, E0515, E0597). |
| `crates/lsaca/src/moveck.rs` | Move, initialization and drop checking. |
| `crates/lsaca/src/codegen/` | C emission: expressions, statements, items, helpers, traits, slices, runtime calls, CMake project. |
| `crates/lsaca/src/driver.rs` | Orchestrates front end, codegen, cache, native build and output layout. |
| `crates/lsaca/src/stdlib_embed.rs` | Generated embedding of `stdlib/src`; never edit by hand. |
| `crates/lsaca-cli/` | The `lsaca` command, help pages, package commands, test runner. |
| `stdlib/src/` | The standard library, written in lsaca. |
| `runtime/` | The C17 ORC runtime linked into generated projects. |
| `scripts/` | Documentation, benchmark and generated-C gates. |
| `docs/` | The manual, tutorial, standard-library reference and this handbook. |

## Where a change belongs

| If you are changing... | Start here | Also check |
| --- | --- | --- |
| A token or literal | `crates/lsaca/src/lexer.rs` | parser tests, docs/language/03-lexical-structure.md |
| Syntax or precedence | `crates/lsaca/src/parser/` | AST, docs grammar, parser tests |
| A name-resolution or type rule | `crates/lsaca/src/typeck/` | HIR lowering, positive and negative tests |
| What may be borrowed | `crates/lsaca/src/borrow.rs` | limitations table and its gate |
| What may be moved or dropped | `crates/lsaca/src/moveck.rs` | ownership chapter and fixtures |
| A diagnostic | `crates/lsaca/src/diag.rs` and the raising site | docs/language/31-error-codes.md, error index |
| Emitted C | `crates/lsaca/src/codegen/` | generated-C gate, runtime ABI |
| Runtime memory management | `runtime/lsaca_rt.c` | ORC tests, leak mode, sanitizers |
| A standard-library API | `stdlib/src/` | regenerate embed, docs/stdlib, examples |
| A CLI command or flag | `crates/lsaca-cli/src/main.rs` | CLI tests, help, README, tutorial |
| Manifest or dependency resolution | `crates/lsaca/src/package.rs` | package fixtures, docs/language/24-packages.md |
| A documentation page | `docs/` | docs_verify, linkcheck, docsite, docs_drift |

When a rule is needed in two layers, put it in one place and call it. The
type checker, codegen and runtime should not each invent their own version of
the same layout rule.

## The generated C project

`lsaca emit-c` writes a self-contained project:

* `main.c` - the entry point and the top-level declarations for the crate;
* one or more `lsaca_unit_*.c` - lowered functions and types, split when the
  program is large;
* `lsaca_rt.h`, `lsaca_rt_internal.h` and the `lsaca_rt_*.c` runtime
  translation units;
* `CMakeLists.txt` - the optional CMake path.

The default driver compiles the generated C directly with the system compiler
and caches the result. Passing `--cmake` writes the project and builds it
through CMake instead. The generated C is a build artifact; it is deterministic
for a given input, and the strict generated-C gate compiles it with
`-Wall -Wextra -Wpedantic -Werror` in release and debug profiles.

Runtime ownership is reference-counted. A generated type stores an ORC header
and a drop hook; `Drop` runs from the release path. References are non-owning
and are never retained, released, traced or dropped. A cycle collector handles
reference cycles with trial deletion. The runtime is single-threaded in the
3.0 line, as recorded in [ADR 0002](../../adr/0002-concurrency.md).

## Tests by layer

| Layer | Location | What it catches |
| --- | --- | --- |
| Unit | `#[cfg(test)]` modules under `crates/lsaca/src/` | A rule, parser case, type rule or codegen detail in isolation. |
| End-to-end | `crates/lsaca/tests/e2e.rs` | A complete program through the real driver. |
| Fixtures | `crates/lsaca/tests/programs/` | Accepted and rejected programs. A `bad_` prefix is expected to fail type checking. |
| Robustness | `crates/lsaca/tests/robustness.rs` | Malformed manifests, modules and packages; timeouts. |
| Module audits | `crates/lsaca/tests/modules_audit.rs` | Visibility and module-tree matrices. |
| Feature gates | `crates/lsaca/tests/v*_features.rs` | A release's acceptance contract stays true. |
| CLI | `crates/lsaca-cli/tests/` | Commands, help, exit codes and package layout. |
| Generated C | `scripts/check_generated_c.py` | Warning-free C, deterministic output, runtime behaviour. |
| Real programs | `examples/programs/` and `crates/lsaca/tests/real_programs/expected/` | End-to-end output against goldens, plus hand-written C references. |
| Documentation | `docs/` fences and `scripts/docs_verify.py` | Examples run and outputs match. |

A compiler bug should get the narrowest test that reproduces it, plus a fixture
if the bug depends on the driver or the stdlib. A borrow-checker bug usually
belongs in the `borrow.rs` test module with a complete program and an
`expect_rejected`/`expect_accepted` helper. A codegen bug usually needs a
generated-C check because the C compiler is part of the contract.

## Documentation pipeline

The documentation is Markdown under `docs/`. [docs/README.md](../README.md)
is the hub. `scripts/docsite.py` renders the site and its sidebar;
`scripts/docs_verify.py` executes fenced `ls` examples;
`scripts/linkcheck.py` checks relative links and anchors;
`scripts/docs_drift.py` checks version claims; `scripts/prose_check.py`
checks the documented release and test claims.

New pages under `docs/development/` appear automatically in the sidebar's
Development group, but they must still be linked from the hub or from another
page so a reader can find them. The site generator resolves links that leave
`docs/` against the repository root, which is why a handbook page can link to
`../../CONTRIBUTING.md` or `../adr/README.md`.

## Constraints worth remembering

* The compiler crate is unsafe-free and dependency-free.
* Generated C must be deterministic and warning-free in both profiles.
* References are non-owning; ORC owns values.
* The language is single-threaded in 3.0. Do not add hidden threads to the
  runtime, collector or stdlib.
* A new diagnostic code is permanent; do not recycle one.
* Generated files (`stdlib_embed.rs`, Unicode tables) come from a script.
* The standard library is source, not a binary interface; changing it means
  regenerating the embed and updating the reference page.
