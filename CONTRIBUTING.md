# Contributing to lsaca

Thanks for your interest. lsaca is a compiler, a C runtime, a standard library,
a CLI, a tutorial and a benchmark suite; there is useful work in all of them,
and a small, well-tested contribution is as welcome as a large one.

## Quick start

```sh
cargo build --release
cargo test --workspace
./target/release/lsaca run examples/hello.ls
```

Requirements: Rust 1.100.1 or newer with Cargo (2024 edition), and a C17
compiler (GCC or Clang; MSYS2 UCRT64 on Windows). CMake 3.16+ is optional and
only needed for `--cmake`. See the [README](README.md#requirements) for the
full setup and `LSACA_CC`.

## What a change needs

| Change | Required companions |
| --- | --- |
| Bug fix | A regression test that fails before the fix; documentation or limitations update if behaviour is described. |
| Language feature | RFC in [rfcs/](rfcs/), release-contract item in [ROADMAP.md](ROADMAP.md), parser/type-checker/codegen/runtime changes, diagnostics, reference chapter, tests, status row. |
| Standard-library item | `.ls` source, regenerated embed, stdlib reference page, runnable examples, tests. |
| CLI command or flag | Focused help, integration tests, CLI docs, tutorial command table, Rust-difference appendix. |
| Diagnostic | Stable `E0xxx` code, exact message, positive/negative tests, error index, limitations row if affected. |
| Performance | A measured before/after on a fixed workload and the release A/B record. |
| Documentation | Executable examples with exact output, working links, and the relevant documentation gate. |

The short rules:

* Keep the compiler crate unsafe-free and dependency-free.
* Do not hand-edit generated files; run the generator.
* Do not change a golden output to match a bug.
* One logical change per pull request.
* A minor release does not break existing programs.
* Run the gates before asking for review.

## Workflow

1. Open an issue for anything larger than a typo, with a minimal reproducer or a
   concrete proposal. For language surface, say which RFC you expect to write.
2. Fork, branch, and write the failing test first.
3. Implement the smallest correct change, following the layer boundaries in
   [the architecture page](docs/development/architecture.md).
4. Add the documentation, diagnostics and status companions.
5. Run the local gates in [quality-gates.md](docs/development/quality-gates.md).
6. Open a pull request that explains what changed, why, and what was tested.

## Read next

* [Design goals](docs/development/design-goals.md) - the three user-facing
  goals, in order, and the discipline that keeps them honest.
* [Contributing handbook](docs/development/contributing.md) - detailed recipes
  for language, standard-library, CLI, diagnostic, performance and
  documentation work.
* [Quality gates](docs/development/quality-gates.md) - every check, what it
  proves, and how to run it.
* [Architecture](docs/development/architecture.md) - pipeline, crate map, test
  layers.
* [Roadmap process](ROADMAP.md#work-process) - RFCs, contracts and releases.

## Community

Participation is governed by [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Report
security issues according to [SECURITY.md](SECURITY.md) instead of a public
issue.
