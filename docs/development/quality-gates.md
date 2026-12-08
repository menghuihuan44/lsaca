# Quality gates

lsaca treats a promise as executable. This page lists the checks that enforce
the promises, what each one proves, and how to run it on a development machine.
The CI definition in [.github/workflows/ci.yml](../../.github/workflows/ci.yml)
is the authority when the two disagree.

A change is not finished when it compiles. It is finished when the relevant
gates are green and the documentation, diagnostics and status rows describe the
new behaviour.

## Fast local loop

Build once, then run the cheap checks while editing:

```sh
cargo build --release
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

For documentation-only work, the narrow loop is:

```sh
python scripts/docs_verify.py --bin target/release/lsaca --page <substring>
python scripts/linkcheck.py
python scripts/docsite.py --check
```

`--page` matches a substring of the repository-relative page path, so
`--page tutorial` checks the tutorial and `--page 12-references` checks
one chapter.

## The gates

### Compiler and runtime

| Gate | Command | What it proves |
| --- | --- | --- |
| Formatting | `cargo fmt --all -- --check` | The Rust tree has one canonical shape. |
| Lints | `cargo clippy --workspace --all-targets -- -D warnings` | No warning-level lint is ignored. |
| Unit and integration tests | `cargo test --workspace` | The compiler, CLI, fixtures and feature gates agree. |
| Rustdoc | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Public documentation links and examples resolve. |
| Embedded stdlib | `python scripts/gen_stdlib_embed.py --check` | `stdlib_embed.rs` matches `stdlib/src`. |
| C runtime | runtime job in CI, or `pwsh runtime/test/run_smoke.ps1` on Windows | The ORC runtime, IO and Unicode suites pass in release, debug and leak modes. |
| Sanitizers | `bash tests/cffi/run_sanitizers.sh` and the sanitizer build in CI | Generated code and the runtime are clean under ASan and UBSan on the CI matrix. |
| Generated C | `python scripts/check_generated_c.py --bin target/release/lsaca --profile both --jobs 4` | Every selected program emits deterministic C that compiles warning-free and runs cleanly in release and debug. |
| Real programs | `python scripts/real_programs.py --bin target/release/lsaca` | The five real programs match their golden output, and their C references agree byte for byte. |

### Documentation and claims

| Gate | Command | What it proves |
| --- | --- | --- |
| Examples | `python scripts/docs_verify.py --bin target/release/lsaca --max-report 80` | Every runnable fence compiles and runs, and every expected output matches. |
| Links | `python scripts/linkcheck.py` | Every relative link and anchor in the checked pages resolves. |
| Site | `python scripts/docsite.py --check` | The documentation site renders every page and link. |
| Version drift | `python scripts/docs_drift.py` | Version statements agree with the workspace version and planned markers are qualified. |
| Prose claims | `python scripts/prose_check.py` | The documented release and test claims match the tree. |
| Error index | `python scripts/check_error_index.py` | Every documented diagnostic code is raised by the compiler and vice versa. |
| Limitations | `python scripts/check_limitations.py --bin target/release/lsaca` | Every behavioural claim in the limitations table is executed. |
| Tutorial structure | `python scripts/check_tutorial.py` | Every chapter has its lsaca-and-Rust section, migration checklist, examples and next link. |
| Benchmarks page | `python scripts/check_bench21.py` | The benchmark page is generated from the archived results and the numbers recompute. |
| Status traceability | `python scripts/check_status.py` | Every status row points at evidence that exists. |

The documentation job and the site job cover different failure modes: the
documentation example gate proves that the code in the page runs, while the
site job proves that the page is reachable, linked, version-consistent and
structurally complete. Run both for a documentation change.

### Benchmarks and release data

| Gate | Command | What it proves |
| --- | --- | --- |
| Benchmark matrix | `python scripts/bench.py --compiler target/release/lsaca` | Fixed workloads still produce the right output, with runtime and compile-time samples. |
| Guard | `python scripts/bench_guard.py --results benchmarks/results/latest.json --baseline <archive>` | Runtime and cold-build medians stay inside the contract tolerances. |
| A/B comparison | paired runs of the previous and current compiler, archived with the release | A performance release has same-host evidence, not only a different machine. |

The benchmark harness is intentionally separate from `cargo test`: it needs
a C compiler, a quiet machine and several minutes. The release contract names
the exact thresholds. The CI benchmark workflows are advisory on shared
runners; the archived release run is the evidence.

## CI jobs

The main workflow has these jobs:

* `fmt`, `stdlib`, `clippy`, `test` - the compiler loop.
* `docs` - public rustdoc with warnings denied.
* `runtime` - the C runtime suite in release, debug and leak modes, plus
  the IO suite.
* `sanitizers` - ASan and UBSan over the runtime, examples and FFI
  acceptance programs.
* `generated-c` - every example and fixture lowered to C, compiled with
  strict warnings, and run.
* `docs-examples` - the runnable documentation pages.
* `real-programs` - the five real programs and their C references.
* `site` - documentation site validation, links, drift, tutorial shape,
  limitations, benchmark page, status traceability and a site build.

The benchmark workflows under `.github/workflows/` are
`benchmark-smoke.yml` (a quick sanity run) and `benchmark-matrix.yml`
(the guarded matrix). They are not part of the per-pull-request gate because
their numbers are only meaningful on a quiet machine.

## When a gate fails

1. Read the first failure, not the last. Later failures are often cascades.
2. Reproduce the command locally with the same binary and the same working
   directory. A failure that only happens in CI usually means a missing tool, a
   path separator, or a locale difference.
3. Decide which side is wrong: the code, the test, or the documentation. Do not
   update a golden output until you can explain why the old output was wrong.
4. If the gate itself is wrong, fix the gate in the same change and explain the
   bug. A gate that is silently skipped is worse than a red gate.
5. If a failure is pre-existing and unrelated, say so in the pull request and
   include the command that reproduces it. Do not leave a red gate unmentioned.

## Release-only checks

A release adds:

* the official benchmark matrix and the same-host A/B comparison against the
  previous release;
* the archived results under `benchmarks/results/archive/<version>/`;
* a regenerated benchmark page and a documentation site build;
* the full workspace test run, rustdoc, generated-C and real-program gates;
* a version bump, `CHANGELOG.md`, `STATUS.md` rows, a release note and an
  annotated tag.

The release checklist in [ROADMAP.md](../../ROADMAP.md) is the source of truth
for the order. A release with a red gate is not a release.
