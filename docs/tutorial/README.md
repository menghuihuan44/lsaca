# The lsaca tutorial

This is a hands-on introduction to lsaca, modelled on *The Rust Programming
Language*. It teaches the language in the order you need it when you write real
programs: start with one file, build a small game, meet the type system, then
spend time on ownership and the standard collections.

The tutorial is a companion to the [language reference](../language/README.md),
not a replacement for it. Each chapter includes an `lsaca and Rust` section
with a table that compares the feature you just learned with the same feature
in Rust, says where the usage differs, and explains *why*: a different memory
model, a deliberate design tradeoff, a feature that is not implemented yet, or
a tooling difference. A short **Migrating from Rust** checklist turns that
comparison into concrete steps for porting code.

Every executable example in this tutorial is run against the compiler by
`scripts/docs_verify.py` before the documentation is published. If you can read
a chapter, you can run its examples.

## Who this is for

You will get the most out of the tutorial if you have written a little code in
any language. Rust experience is helpful but not required: the `lsaca and Rust`
sections explain the Rust behaviour from scratch, then point out what lsaca does
differently.

## The chapters

| Chapter | What you build | Rust book counterpart |
| --- | --- | --- |
| [1. Hello, lsaca](01-hello-lsaca.md) | Your first program and package | Getting started |
| [2. A guessing game](02-guessing-game.md) | A program that reads input and loops | Programming a Guessing Game |
| [3. Common programming concepts](03-common-concepts.md) | Variables, functions, control flow and arrays | Common Programming Concepts |
| [4. Understanding ownership](04-understanding-ownership.md) | Moves, `Drop`, borrowing and shared cells | Understanding Ownership |
| [5. Structs, enums and matching](05-structs-enums-and-matching.md) | A small shape library | Structs, Enums and Pattern Matching |
| [6. Collections and iterators](06-collections-and-iterators.md) | A word-frequency program | Common Collections and Iterators |
| [7. Packages, modules and the command line](07-packages-modules-and-cli.md) | A multi-file package, package tests and a tour of the CLI | Packages, Crates and Modules |
| [8. Error handling](08-error-handling.md) | Recoverable errors, `?` and panics | Error Handling |
| [9. Generics, traits and lifetimes](09-generics-traits-and-lifetimes.md) | Generic code, shared behavior and borrowed fields | Generic Types, Traits and Lifetimes |
| [10. Closures](10-closures.md) | Function values that capture their environment | Closures and Iterators |
| [11. Smart pointers and shared state](11-smart-pointers-and-shared-state.md) | `Box`, `Rc`, trait objects and cycles | Smart Pointers |
| [12. A real program](12-a-real-program.md) | A word-count program built from the whole language | A Final Project |
| [Appendix A. The Rust difference matrix](appendix-a-rust-difference-matrix.md) | One-page reference for every comparison | — |

The tutorial stops at twelve chapters, but the [language reference](../language/README.md)
covers the remaining corners of the language in depth.

## Conventions

* A fenced block tagged `ls` is a complete lsaca program. The `text` block
  directly after it is the exact output of running that program. Examples that
  read standard input say so in the surrounding text; the gate feeds the marked
  input and compares the output byte for byte.
* A fenced block tagged `console` is a shell command. It is not executed as
  part of the documentation gate, because it depends on your installation.
* A fenced block tagged `rust` is not runnable lsaca code. It illustrates a
  syntax shape, a rejected program, or the Rust equivalent of an lsaca example.
* Code that is expected to fail is tagged `ls,compile-fail` and is checked
  against the compiler's real diagnostic.
* Paths are written relative to the current example. `lsaca run` with no file
  argument operates on the nearest package, so the package examples show the
  directory tree instead of a command that depends on where you unpacked the
  repository.

## The Rust difference labels

The `lsaca and Rust` section in each chapter uses five labels. They answer the
question "why is this different?" directly:

| Label | Meaning |
| --- | --- |
| **Same** | The syntax and the behaviour are the same; no Rust habit needs to change. |
| **Different model** | Both languages have the feature, but the underlying model is different (for example ORC instead of Rust's reference counting plus `RefCell`, or value-semantics `Box`). The difference is not a missing feature. |
| **Not implemented yet** | Rust has the feature, lsaca does not have it yet, and the limitation is recorded in [Known limitations](../language/limitations.md) or the [roadmap](../language/16-roadmap.md). |
| **Design tradeoff** | lsaca deliberately keeps the feature smaller or simpler. The reason is stated, and the feature is not expected to match Rust later. |
| **Tooling** | The language feature may be the same, but the command, manifest or package workflow differs. |

A difference can have more than one cause. When it does, the table says so
instead of hiding the tradeoff behind a single label.

## Where to go next

* [Getting started](../language/01-getting-started.md) is the shorter
  installation-and-tools guide.
* [The language reference](../language/README.md) is the complete description of
  every feature.
* [Known limitations](../language/limitations.md) lists what lsaca does not do
  yet, with workarounds.
* [Roadmap and deviations from Rust](../language/16-roadmap.md) explains the
  release plan and the design direction.
