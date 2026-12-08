# Contributing to lsaca

Thank you for considering a contribution. lsaca needs compiler work, runtime
work, standard-library work, CLI work, tests, documentation and benchmarks, and
a useful contribution does not have to be a large one. Fixing a broken example,
adding a regression test or correcting a stale sentence is real work.

This page is the short version. The detailed handbook is in
[the development handbook](README.md):

* [design goals](design-goals.md)
* [contributing handbook](contributing.md)
* [quality gates](quality-gates.md)
* [architecture](architecture.md)

## Before you start

You need:

* Rust 1.100.1 or newer with Cargo (the repository uses the 2024 edition);
* a C17 compiler: GCC or Clang, MSYS2 UCRT64 on Windows, or the compiler named
  by `LSACA_CC`;
* optionally CMake 3.16+ and Ninja for the `--cmake` build path.

Build and try the compiler:

```sh
cargo build --release
./target/release/lsaca run examples/hello.ls
```

On Windows the binary is `target\release\lsaca.exe`. The repository's
`README.md` covers toolchain setup and troubleshooting in more detail.

## The contribution contract

Every change carries its evidence. What counts as evidence depends on the
change:

| Change | What must come with it |
| --- | --- |
| Bug fix | A test that fails before the fix and passes after it. |
| New language surface | An accepted RFC in `rfcs/`, a release-contract item, parser/type-checker/codegen/runtime work as needed, diagnostics with stable codes, a reference chapter, tests and a status row. |
| New standard-library item | The `.ls` source, regenerated `stdlib_embed.rs`, a stdlib reference page, runnable examples and tests. |
| New CLI command or flag | Focused help, integration tests, CLI documentation, the tutorial's command table and the Rust-difference appendix. |
| New or changed diagnostic | A stable `E0xxx` code, an exact message, positive and negative tests, the error index, and any affected limitations row. |
| Performance change | A benchmark workload or a measured before/after on an existing one, plus the same-host comparison in the release record. |
| Documentation change | Examples that run and match their output, updated links, and the relevant documentation gate. |

The non-negotiables:

* `crates/lsaca` is `#![forbid(unsafe_code)]` and has no third-party
  dependencies. Keep it that way.
* Generated files are generated. Do not hand-edit
  `crates/lsaca/src/stdlib_embed.rs` or the Unicode tables; run the
  generator named in the file header.
* A bug fix must not "fix" a golden output by rewriting the expected text.
  Explain why the old output was wrong and change the test with the code.
* No breaking change in a minor release. Deprecate first, remove in a major
  release with a written note.
* One logical change per pull request. A refactor that enables a feature can be
  its own pull request when it is easier to review separately.
* Keep the gates green. A pull request that leaves a known red gate is not
  ready for review unless the failure is unrelated and explained.

## Workflow

1. **Open an issue for anything larger than a typo.** Describe the problem, the
   smallest program or command that shows it, and the behaviour you expect. For
   a language or standard-library surface change, say which RFC you expect to
   write; a maintainer will tell you whether the change fits the current
   contract.
2. **Fork and branch.** Use a short branch name such as
   `fix/borrow-message` or `docs/contributing`.
3. **Write the failing test first.** A compiler bug should have a fixture or a
   unit test that reproduces it. A documentation bug should have the wrong
   output or link captured before the fix.
4. **Implement the smallest correct change.** Follow the layer boundaries in
   [architecture.md](architecture.md); do not put type rules in
   codegen or C runtime behaviour in the parser.
5. **Add the companions.** Tests, diagnostics, documentation, status row and
   changelog entry as the table above requires.
6. **Run the local gates.** Start with the fast ones, then the full set. The
   commands are in [quality-gates.md](quality-gates.md).
7. **Open a pull request.** Explain what changed, why, and which tests or
   documentation pages were updated. Link the issue and the RFC.

## Recipes

### Adding a language feature

Language features are expensive because every layer must agree. The usual
order is:

1. RFC in `rfcs/` with summary, motivation, design, drawbacks, alternatives
   and compatibility. Use the template in `rfcs/README.md`.
2. A frozen contract item in `ROADMAP.md` with exit criteria and an explicit
   not-doing list.
3. Lexer and parser changes under `crates/lsaca/src/parser/`, with grammar
   tests.
4. Type checking and lowering under `crates/lsaca/src/typeck/`. The HIR is the
   contract between the front end and codegen; document the new node.
5. Ownership, borrow and move checking in `crates/lsaca/src/borrow.rs` and
   `crates/lsaca/src/moveck.rs` when the feature changes what may be borrowed,
   moved or dropped.
6. C generation under `crates/lsaca/src/codegen/` and runtime support under
   `runtime/`. Generated C must be warning free under the strict flags.
7. Diagnostics: stable code, message and span. Add the code to
   `docs/language/31-error-codes.md` and the index gate.
8. Documentation: a reference chapter, tutorial coverage where it belongs, a
   limitations or deviations row if the feature has edges, and a status row.
9. Tests: unit tests near the rule, a program fixture for end-to-end behaviour,
   and a generated-C check if the feature changes emitted code.

If the feature can be built as a library type first, prefer the standard
library over new syntax. The language surface is the most expensive part of the
project to change.

### Adding a standard-library item

The standard library is ordinary lsaca source in `stdlib/src/`.

1. Add or edit the `.ls` file, keeping the existing naming and documentation
   style. Public items need doc comments.
2. Regenerate the embedded copy:

   ```sh
   python scripts/gen_stdlib_embed.py
   python scripts/gen_stdlib_embed.py --check
   ```

3. Add a reference page under `docs/stdlib/` or extend the existing page.
   Runnable examples must be in `ls` fences with exact output.
4. Add tests under `crates/lsaca/tests/` or a unit test when the item is
   compiler-backed. Add the item to the status traceability table if it
   changes a status claim.
5. Run the docs-example gate for the page you touched and the full workspace
   tests.

### Adding a CLI command or flag

The CLI lives in `crates/lsaca-cli/src/main.rs`; integration tests live in
`crates/lsaca-cli/tests/`.

1. Add the command or flag to the parser, the overview help and a focused
   `lsaca help <command>` page.
2. Choose exit codes deliberately: 0 success, 1 a package or build failure,
   2 usage error, 101 an internal panic. Document them in the focused help.
3. Add integration tests for success, failure and misuse. Use a temporary
   directory and never depend on the current working directory's packages.
4. Update `docs/language/01-getting-started.md` (command table and help
   block), `README.md` (command block), the tutorial chapter that introduces
   the command, the Rust-difference appendix and `STATUS.md`.
5. Rebuild the release binary and compare the help block with the binary, not
   with your memory.

### Changing a diagnostic

* Keep the code stable. If a code must disappear, mark it as removed in the
  error index and in the changelog; do not recycle it for a different meaning.
* Keep the message specific and actionable. Include the found type, the missing
  lifetime or the operation that is not allowed when it helps.
* Test the exact message fragment and the span. A diagnostic that points at the
  standard library instead of the user's line is a bug even if the code is
  correct.
* Update `docs/language/31-error-codes.md`, the diagnostic index gate, and any
  limitations case that asserts the old message.
* If the diagnostic changes a documented limitation, update the row and
  `scripts/check_limitations.py` in the same change.

### Optimizing the compiler or runtime

* Measure before changing. Use `scripts/bench.py` with a fixed workload and
  record the machine, the compiler and the number of runs.
* Keep the output identical. The benchmark harness checks outputs through
  independent oracles; a faster wrong answer is not a win.
* Check both the cold and the cached path. A codegen change that speeds up the
  C compiler but grows the generated C can still regress the cold build.
* Run the same-host A/B against the previous release before claiming a
  performance release. The release contract requires it.
* Do not trade correctness for speed. A relaxed check needs an RFC, a
  diagnostic and a limitations entry.

### Improving documentation

* Run the examples. `scripts/docs_verify.py --page <substring>` checks the
  pages whose path contains the substring.
* Keep output blocks exact. Trailing spaces, blank lines and diagnostics are
  part of the contract.
* Put user-facing rules in `docs/language/`, the guided path in
  `docs/tutorial/`, and contributor material in `docs/development/`.
* When a page promises a future release, link the contract and use "planned"
  only when a contract item exists. `scripts/docs_drift.py` rejects stale
  version claims and unqualified planned promises.
* Run the link checker and the documentation-site check after moving a page.

## Tests and fixtures

| Layer | Location | Use it for |
| --- | --- | --- |
| Unit tests | alongside the code in `crates/lsaca/src/` | a rule, a parser case, a codegen detail |
| End-to-end | `crates/lsaca/tests/e2e.rs` and `tests/programs/` | compile and run a complete program |
| Robustness | `crates/lsaca/tests/robustness.rs` | malformed input, timeouts, loader fuzzing |
| Module audits | `crates/lsaca/tests/modules_audit.rs` | module and visibility matrices |
| Feature gates | `crates/lsaca/tests/v*_features.rs` | a released feature's acceptance contract |
| CLI | `crates/lsaca-cli/tests/` | commands, help, exit codes, package layout |
| Documentation | `docs/` fences | examples and exact output |
| Generated C | `scripts/check_generated_c.py` | warning-free C in release and debug |
| Real programs | `examples/programs/` and `crates/lsaca/tests/real_programs/expected/` | end-to-end programs against golden output |

A program fixture under `crates/lsaca/tests/programs/` whose name starts with
`bad_` is expected to be rejected by the type checker; a fixture whose name
does not start with `bad_` is expected to compile. Do not put a negative
fixture under a different prefix and expect the fixture gate to discover it.

When a fixture produces a diagnostic, assert the code and a stable message
fragment, not the whole rendered message unless the test is specifically a
snapshot of that message. Span assertions are worth adding when the bug was a
wrong location.

## Commits and pull requests

* Write the commit subject in the imperative mood:
  `cli: add tree --depth`, `borrowck: close a projection leak`,
  `docs: explain the contribution gate`.
* Keep the body focused on why. The diff shows what changed.
* Reference the issue and RFC in the body when they exist.
* Do not force-push a branch under review unless a maintainer asks for a
  rebase. Review comments are easier to follow on stable history.
* A pull request is ready when the gates are green, the documentation is
  updated, and the description says what was not done and why.

## Review checklist

A reviewer will ask:

* Does the change have a test that would fail without it?
* Does it follow the layer boundaries, or does it duplicate a rule?
* Are diagnostics stable, specific and correctly located?
* Are the documentation example outputs exact and executed?
* Is a limitation, deviation or status row now stale?
* Does the change add surface that the contract does not cover?
* Is a generated file consistent with its source?
* Is the performance claim measured on this machine and recorded?

## Community

Participation is governed by [CODE_OF_CONDUCT.md](../../CODE_OF_CONDUCT.md). Report
security issues according to [SECURITY.md](../../SECURITY.md), not in a public issue.

If you are unsure whether a change is in scope, open an issue before writing
the code. A short design discussion is cheaper than a large pull request that
cannot be merged.
