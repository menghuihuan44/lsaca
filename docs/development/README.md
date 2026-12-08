# Development handbook

This handbook is for people who build, test, document or review lsaca. It is
the long form of [CONTRIBUTING.md](../../CONTRIBUTING.md); the [README](../../README.md)
is the project overview and [docs/README.md](../README.md) is the user
documentation hub.

## Start here

| If you want to... | Read |
| --- | --- |
| Understand what lsaca optimizes for | [Design goals](design-goals.md) |
| Make your first contribution | [Contributing](contributing.md) |
| Run the checks CI runs | [Quality gates](quality-gates.md) |
| Find where a compiler change belongs | [Architecture](architecture.md) |
| Know how releases are scoped | [Roadmap process](../../ROADMAP.md#work-process) |
| Read the 3.0 subtraction audit | [Subtraction audit 3.0](subtraction-audit-3.0.md) |

## Ground rules

* The compiler crate is `#![forbid(unsafe_code)]` and has no third-party
  dependencies. The C runtime is where unsafe code lives, and it is reviewed and
  sanitized separately.
* Every change carries tests and documentation. The definition of done in
  [ROADMAP.md](../../ROADMAP.md) lists the full set.
* Language and standard-library surface changes need an RFC in
  [rfcs/](../../rfcs/) and a contract item before implementation.
* A minor release does not break existing programs. Deprecate first; remove in a
  major release with a written note.
* Generated files are generated. See the file header for the script that
  produces it.
* A red gate blocks a release. Do not hide a failure by editing the expected
  output.

## How work is scoped

The release process is in [ROADMAP.md](../../ROADMAP.md):

1. an RFC for new surface;
2. a frozen version contract with scope, exit criteria and a not-doing list;
3. implementation with tests, documentation and diagnostics;
4. the quality gates;
5. the release checklist, archive and tag.

[STATUS.md](../../STATUS.md) is the source of truth for what is complete. If a
status row and a page disagree, the row is wrong until it is updated with
evidence.

## Getting help

Open an issue with a minimal reproducer or a documentation link. For a design
question, describe the program you are trying to write and the rule that blocks
it; that is more useful than a feature name alone. Security reports should use
[SECURITY.md](../../SECURITY.md), not a public issue.
