# Security policy

## Supported versions

The current release line receives security fixes. Older minor releases are not
maintained; their fixes, if any, are part of the next release. Check the
[release history](docs/releases.md) for the current line.

## Reporting a vulnerability

Do not open a public issue with exploit details. Report privately through the
repository's hosting platform, for example a GitHub security advisory or a
private message to a maintainer. If neither channel is available, open a
minimal public issue asking for a private contact without including the
details.

Please include:

* the release or commit you tested;
* the host platform, C compiler and build profile;
* a complete `.ls` program or command that reproduces the problem;
* the observed behaviour, and why you believe it is a security problem;
* whether the issue requires untrusted input, FFI, or a particular runtime
  configuration.

We will acknowledge the report as soon as we can, reproduce it, and agree on a
disclosure plan with you. We do not operate a bug bounty.

## What is in scope

* the compiler: lexer, parser, type checker, borrow and move checkers, codegen,
  package and module loaders;
* the CLI, including path resolution and generated build commands;
* the C17 runtime: ORC reference counting, the cycle collector, strings,
  vectors, maps, IO and Unicode;
* the standard library where it exposes memory-safety or capability issues;
* the generated C, when a source program should not be able to produce unsafe
  output.

## What is not in scope

* a program that uses `unsafe` FFI to break its own invariants (the FFI
  contract documents the boundary);
* denial of service from a program that is intentionally resource-exhausting,
  unless the compiler or runtime turns valid input into unbounded work;
* vulnerabilities in a third-party C compiler, libc or platform runtime;
* missing hardening that is already listed as a known limitation.

## Security expectations for generated programs

lsaca programs are memory-safe without a tracing collector: references are
checked by a conservative borrow checker, and ORC keeps values alive. A bug that
lets a safe program read freed memory, forge an owned value, or violate the
borrow rules is a security bug and should be reported with a minimal
reproducer.
