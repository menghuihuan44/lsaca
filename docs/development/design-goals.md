# Design goals

This page is the long form of the three goals in the project
[README](../../README.md#design-goals). They decide what a release may add,
what it may refuse, and what it must prove before it ships.

The goals are ordered. The first two describe what the language optimizes for.
The third is a constraint: a change that makes the project less honest is not
accepted, even when it would make a demonstration look better.

## 1. Learnable and ergonomic

lsaca should be productive for someone who knows Rust, and approachable for
someone who does not. That does not mean copying Rust: it means keeping the
parts that carry their weight and removing the parts that only carry ceremony.

What this goal buys:

* **Rust-adjacent syntax and semantics.** Functions, structs, enums, pattern
  matching, traits, generics, closures and the question-mark operator work the
  way a Rust user expects. Ownership and moves are checked, and a conservative
  borrow checker rejects some programs that Rust would accept.
* **A deliberately small surface.** No user-defined macros, no derive
  attributes, no external crates, no implicit conversions, and one standard
  library that is ordinary lsaca source. A feature that needs a new concept
  must justify the concept, not only the use case.
* **Lifetimes without annotations in the common case.** A reference field does
  not need a named lifetime parameter:
  ```ls
  struct View {
      data: &[i64],
  }
  ```
  The older `struct View<'a> { data: &'a [i64] }` form still compiles. The
  checker tracks the loans directly; the annotations were never used to decide
  what is accepted.
* **Errors that point at the cause.** Every user-visible diagnostic has a
  stable `E0xxx` code, a message, and an entry in the
  [error-code index](../language/31-error-codes.md). A limitation that cannot be
  fixed yet is listed with a workaround rather than hidden.
* **Documentation that is part of the product.** The tutorial teaches in order,
  every chapter has a runnable example and an lsaca-versus-Rust section, and
  every reference page is checked against the compiler.

What this goal costs:

* The borrow checker is conservative. Some programs need a restructure, an
  index, or an owned copy instead of a borrow.
* The language is smaller than Rust. There are no associated types, no
  user-defined macros, no variadics, and no trait coherence beyond what the
  stdlib and local `impl`s need.
* Surface changes are slow on purpose: they need an RFC, a contract item and
  documentation before they can ship.

How it is checked: the documentation-example gate executes every runnable
fence, the tutorial-structure gate keeps the chapter shape, the error-code gate
requires every documented code to be raised, and the limitation gate executes
the behavioural claims in the limitations table.

## 2. Predictable performance and memory

lsaca is compiled ahead of time to C17 and linked with the system C compiler.
There is no virtual machine, no tracing collector and no stop-the-world pause.
Performance should be close enough to C that a program does not need a rewrite,
and memory behaviour should be explainable from the source.

What this goal buys:

* **Native output.** The generated C is readable, deterministic, and warning
  free under the project's strict flags. `lsaca emit-c` shows the complete
  project when you want to inspect or embed it.
* **Deterministic destruction.** ORC frees acyclic values when the last owner is
  released, and `Drop` runs at that point. Cycles are collected by a
  trial-deletion collector, so the common case does not pay for cycle detection.
* **A measured release contract.** Every release runs the benchmark matrix and
  records the result under `benchmarks/results/archive/`. The current
  target is a median within 1.3x of C. The 3.0.0 matrix measured 1.23x, with a
  cold single-file build median under one second and cached rebuilds that skip
  the C compiler.
* **No hidden runtime services.** The language is single-threaded in the 3.0
  line. The collector runs on the program thread; there is no background
  collector, no concurrent mutation, and no finalizer thread.

What this goal costs:

* lsaca is not the fastest language in the matrix. `binary_trees` is about
  13x C because every allocation is reference counted; `map_ref_views` is
  about 3x C because shared references in a `HashMap` keep the map alive and
  prevent some optimizations. These gaps are recorded rather than hidden.
* The benchmark matrix is a release gate, so performance work is scheduled like
  any other feature and cannot be claimed from a micro-benchmark alone.
* The single-threaded contract is deliberate. Concurrency is a separate release
  with its own design, not an unannounced runtime feature.

How it is checked: the benchmark harness runs fixed workloads and verifies
their output against independent oracles; the benchmark page is generated from
the archive and checked by `scripts/check_bench21.py`; the same-host A/B
run compares a release against the previous one; and the incremental speed
guard keeps the cached build path from regressing.

## 3. Honest and verifiable

This is the goal that makes the other two trustworthy. A claim is not part of
the project until something executes it.

What this goal buys:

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
  contract requires a written reason. A release that ships less is a smaller
  release, not a quiet exception.
* **Traceability.** [Status traceability](../status-traceability.md) connects
  each status claim to a test or a gate. The `STATUS.md` table is the
  source of truth for what is complete, partial, missing or deliberately
  different.
* **Subtraction.** Every third release includes an audit of what was removed,
  what replaced it, and what was retained on purpose. The 3.0 audit is
  [here](subtraction-audit-3.0.md).

What this goal costs:

* A feature takes longer, because tests, documentation, diagnostics and the
  status row ship with the code.
* A gate can fail for documentation drift, not only for a compiler bug. That is
  the point, but it means a change is not finished when the code compiles.
* Some things are deliberately not promised: editor integration, a package
  registry, concurrency before its release, and performance numbers from a
  machine other than the recorded one.

How it is checked: the quality gates in [quality-gates.md](quality-gates.md)
are the complete list. The short version is that the documentation, the
diagnostics index, the limitations table, the benchmark page, the status table
and the real programs are all machine-checked.

## What lsaca does not optimize for

* **A feature checklist.** Matching another language feature by feature is not
  a goal. A missing feature is added when it unblocks a real program or closes
  a correctness gap, not because a comparison table has an empty cell.
* **Maximum single-thread throughput at any cost.** The current model favours
  deterministic memory management and a small runtime over the last few percent
  of allocation performance.
* **Source compatibility with Rust.** lsaca borrows syntax and ideas; it does
  not compile Rust, and it does not need to accept every Rust spelling.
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

The goals also imply a bias toward depth. New surface has to earn its place by
making a real program possible, closing a documented defect, or satisfying an
accepted RFC. Once a capability exists, the next release should make it
correct, fast, well-diagnosed and well-documented before adding another
capability. The concrete release sequence is a decision for ROADMAP.md and the
release contract, not something this page freezes.
