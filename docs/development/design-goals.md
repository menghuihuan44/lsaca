# Design goals

This page is the long form of the three goals in the project
[README](../../README.md#design-goals). They are user-facing goals, in order:
ease of learning and writing first, performance second, and a standard library
that covers everyday work third. The process that keeps the project honest is
described at the end; it supports the goals but is not a fourth goal.

The order matters when the goals pull against each other. A smaller language is
easier to learn but less expressive; a faster runtime can cost compile time; a
larger standard library saves users work but adds surface to maintain. The
project resolves those conflicts in the stated order: first make the common path
easy, then make it fast enough not to worry about, then make the standard
library cover the job.

## 1. Easy to learn, use and write

lsaca should be productive for someone who knows Rust, and approachable for
someone who does not. The target is not "Rust with fewer features"; it is a
language a user can learn in a reasonable amount of time and then use to write a
small, useful, runnable program without fighting the type system or the
toolchain.

What this goal buys:

* **Rust-adjacent syntax and semantics.** Functions, structs, enums, pattern
  matching, traits, generics, closures and the question-mark operator work the
  way a Rust user expects. Ownership and moves are checked, so the mental model
  transfers.
* **A deliberately small surface.** No user-defined macros, no derive
  attributes, no implicit conversions and no third-party package ecosystem in
  the default workflow. There is one standard library, written in lsaca itself.
  A feature that needs a new concept must justify the concept, not only the use
  case.
* **Lifetimes without annotations in the common case.** A reference field does
  not need a named lifetime parameter:

  ```ls
  struct View {
      data: &[i64],
  }
  ```

  The older `struct View<'a> { data: &'a [i64] }` form still compiles. The
  checker tracks the loans directly; the annotation was never what decided
  whether a program is accepted.
* **One guided path.** The tutorial starts at "hello" and ends with a real
  command-line program. Every chapter has runnable examples, an
  lsaca-and-Rust comparison, a migration checklist and exercises. A reader does
  not have to assemble a learning path from blog posts.
* **Errors that point at the cause.** Every user-visible diagnostic has a
  stable `E0xxx` code, a message and an entry in the
  [error-code index](../language/31-error-codes.md). A limitation that cannot be
  fixed yet is listed with a workaround rather than hidden.

What this goal costs:

* The borrow checker is conservative. Some programs need a restructure, an
  index or an owned copy instead of a borrow.
* The language is smaller than Rust. There are no associated types, no
  user-defined macros, no variadics, and no trait coherence beyond what the
  standard library and local `impl`s need.
* Surface changes are slow on purpose: they need an RFC, a contract item and
  documentation before they ship.
* "Easy" is not "effortless". Ownership and borrowing still have to be learned;
  the goal is to shorten the ramp and remove ceremony, not to pretend the model
  is trivial.

How it is checked: the documentation-example gate executes every runnable fence,
the tutorial-structure gate keeps the chapter shape, and the real-program gate
runs five complete programs. The limitation gate executes every behavioural
claim in the limitations table, so a papercut that is documented is also
reproduced.

## 2. Performance without anxiety

lsaca is compiled ahead of time to C17 and linked with the system C compiler.
There is no virtual machine, no tracing collector and no stop-the-world pause.
The goal is not to win every benchmark. It is to be fast enough, and predictable
enough, that performance is not the thing a user has to keep thinking about.
They should spend their attention on the algorithm, the data model and the
program, not on runtime tuning.

What this goal buys:

* **Native output.** The generated C is readable, deterministic and warning
  free under the project's strict flags. `lsaca emit-c` shows the complete
  project when you want to inspect or embed it.
* **Deterministic destruction.** ORC frees acyclic values when the last owner is
  released, and `Drop` runs at that point. Cycles are collected by a
  trial-deletion collector, so the common case does not pay for cycle detection.
  There is no finalizer thread and no background collector.
* **A measured release contract.** Every release runs the benchmark matrix and
  records the result under `benchmarks/results/archive/`. The current
  target is a median within 1.3x of C. The 3.0.0 matrix measured 1.23x, with a
  cold single-file build median under one second and cached rebuilds that skip
  the C compiler.
* **A regression gate.** A release cannot quietly get slower: the benchmark
  harness compares the previous and current compiler on the same host, and the
  incremental speed guard watches the cached build path.

What this goal costs:

* lsaca is not the fastest language in the matrix. In the 3.0.0 numbers,
  `binary_trees` is 12.03x C because by-value tree semantics copy the
  subtree; `string_build` is 5.33x and `map_ref_views` is 2.88x.
  These gaps are recorded and worked on rather than hidden.
* Compile time is part of the experience. Emitting C and invoking the C
  compiler costs more than a single-pass compiler; the cold-build and cached
  numbers are tracked for that reason.
* The single-threaded contract is deliberate. Concurrency is a separate release
  with its own design, not an unannounced runtime feature, and the current
  performance numbers are single-threaded numbers.

How it is checked: the benchmark harness runs fixed workloads and verifies their
output against independent oracles; the benchmark page is generated from the
archive and checked by `scripts/check_bench21.py`; the same-host A/B run
compares a release against the previous one; and the speed guard blocks a
regression outside the contract tolerances.

## 3. A standard library that is rich and convenient

The standard library is part of the language experience, not an optional add-on.
A user should be able to write an ordinary tool - read files, parse text, use
collections, handle errors, talk to the network, inspect the environment - with
the standard library and without leaving the language to search for a package.

What this goal buys:

* **A broad core, written in lsaca.** The library covers strings and Unicode
  (`String`, `&str`, `char`), `Vec`, `HashMap`,
  `HashSet`, iterators, `Option`, `Result` and the error
  trait, formatting and printing, file, path and stream IO, environment and
  process control, TCP and UDP, time, math, and the C string and pointer types
  used at the FFI boundary.
* **One documented place to look.** The standard library has its own reference
  pages, examples and tests. A common task should have an obvious home, not a
  choice between five community packages with different APIs.
* **A default that stays in the language.** Ordinary programs should not need
  external packages at all. Local code sharing uses path dependencies in
  `lsaca.toml`; there is no registry in the design. That keeps the
  toolchain small and the supply chain simple, and it makes the standard library
  the place where common needs are solved.
* **Dogfooding.** The five real programs in `examples/programs/` use the
  standard library end to end: JSON, Markdown, a Lisp interpreter, word
  statistics and a line indexer. They are compiled, run and compared against
  hand-written C references in CI.

What this goal costs:

* The ecosystem is smaller than Rust's. There is no Serde, no regex, no HTTP
  server framework, no database driver in the standard library, and no registry
  to fill those gaps. Some users will need to write the missing piece, use the
  FFI layer, or wait for a release.
* Every addition is maintained by this project. That is why additions need an
  RFC and a contract item instead of appearing as an unreviewed convenience.
* "Enough" is not "everything". The standard library targets ordinary tools and
  the language's own needs; specialized domains are deliberately out of scope
  until a real program requires them.

How it is checked: the standard-library embedding check keeps the generated
embedding in sync with `stdlib/src`; the standard-library and runtime jobs
exercise the implementation; the documentation gates execute the reference
examples; and the real-program gate proves that complete tools can be written
with the library alone.

## How the goals stay honest

Honesty is the engineering discipline that makes the three goals credible. It is
not a fourth goal, and it does not get traded against them.

* **Executable documentation.** Every runnable example in the manual and the
  tutorial is compiled and run by `scripts/docs_verify.py`; output blocks
  are compared exactly.
* **Executable limitations.** Every behavioural row in
  [the limitations table](../language/limitations.md) has a case in
  `scripts/check_limitations.py`. Fixing a limitation without updating the
  row fails the gate; changing the row without changing the compiler also
  fails.
* **Frozen release contracts.** A release starts by freezing its scope, exit
  criteria and not-doing list in [ROADMAP.md](../../ROADMAP.md). Changing the
  contract requires a written reason.
* **Traceability.** [Status traceability](../status-traceability.md) connects
  each status claim to a test or a gate. The `STATUS.md` table is the
  source of truth for what is complete, partial, missing or deliberately
  different.
* **Subtraction.** Every third release audits what was removed, what replaced it
  and what was retained on purpose. The 3.0 audit is
  [here](subtraction-audit-3.0.md).

## What lsaca does not optimize for

* **A feature checklist.** Matching another language feature by feature is not
  a goal. A missing feature is added when it unblocks a real program or closes a
  correctness gap, not because a comparison table has an empty cell.
* **Maximum single-thread throughput at any cost.** The current model favours
  deterministic memory management and a small runtime over the last few percent
  of allocation performance.
* **Source compatibility with Rust.** lsaca borrows syntax and ideas; it does
  not compile Rust and does not need to accept every Rust spelling.
* **Ecosystem breadth for its own sake.** A registry full of packages is not a
  substitute for a standard library that covers the common job.
* **Hiding incompleteness.** A "not implemented yet" row is better than a
  half-working feature that silently changes behaviour.

## From goals to releases

The goals feed the process in [ROADMAP.md](../../ROADMAP.md):

1. An undocumented surface change starts as an RFC in [rfcs/](../../rfcs/).
2. The release contract freezes scope and exit criteria before implementation.
3. The definition of done requires tests, documentation, diagnostics and a
   status row, not only working code.
4. CI enforces the promises; a red gate blocks the release.
5. A release that cannot meet its contract is re-scoped in writing, never
   quietly downgraded.

The goals also imply a bias toward depth in the language surface. A new language
feature has to earn its place by making a real program possible, closing a
documented defect, or satisfying an accepted RFC. Once a capability exists, the
next release should make it correct, fast, well-diagnosed and well-documented
before adding another concept. That is a policy for choosing work, not a promise
about a specific release number; the concrete sequence belongs to ROADMAP.md and
the release contract.

This bias does not freeze the standard library. Goal 3 stays active: a common
task that currently forces users to look outside the language is a valid reason
to add a library facility, and library completeness is part of the product.
"Depth" means exhausting the quality of existing capabilities before adding
another language concept, not refusing to fill common library gaps.
