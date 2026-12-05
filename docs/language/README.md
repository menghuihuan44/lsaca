# The lsaca language reference

This is the complete description of the language as implemented in version
2.6.0. It is a reference, not a course: every page states the rules, the
diagnostics and the edge cases. If you are learning lsaca, start with the
[tutorial](../tutorial/README.md) and come back here for details.

The chapter numbers are stable. Links, diagnostics and release notes point at
them, so pages are added at the end rather than inserted in the middle.

## Foundations

| Page | What it covers |
| --- | --- |
| [1. Getting started](01-getting-started.md) | Installing the compiler, the first program, packages, build profiles |
| [2. Program structure](02-program-structure.md) | Files, items, `main`, the compilation unit |
| [3. Lexical structure](03-lexical-structure.md) | Tokens, comments, literals, identifiers |
| [4. Types](04-types.md) | Scalars, compounds, user types, inference, casts |

## Values, expressions and control flow

| Page | What it covers |
| --- | --- |
| [6. Variables and mutability](06-variables-and-mutability.md) | Bindings, `mut`, shadowing, destructuring |
| [7. Operators](07-operators.md) | Arithmetic, comparison, logic, assignment, precedence |
| [8. Statements and control flow](08-statements-and-control-flow.md) | `if`, `loop`, `while`, `for`, `break`, `continue` |
| [9. Functions](09-functions.md) | Parameters, return values, recursion, function values |
| [28. Loop labels](28-loop-labels.md) | Labelled `break` and `continue` |

## Data and abstraction

| Page | What it covers |
| --- | --- |
| [10. Structs, enums and impl](10-structs-enums-and-impl.md) | The three struct forms, variants, methods, associated functions |
| [13. Pattern matching](13-pattern-matching.md) | Match, guards, or-patterns, destructuring, exhaustiveness |
| [17. Generics](17-generics.md) | Generic functions and types, monomorphisation |
| [18. Traits](18-traits.md) | Protocol traits, implementations, bounds |
| [25. Trait objects](25-trait-objects.md) | `dyn` values and dynamic dispatch |
| [27. Arrays](27-arrays.md) | Fixed-size arrays, indexing, the by-value iteration gap |
| [29. Lifetimes](29-lifetimes.md) | Reference fields and the lightweight lifetime rules |

## Text

| Page | What it covers |
| --- | --- |
| [22. Characters and Unicode](22-characters-and-unicode.md) | `char`, UTF-8 strings, byte and character indices |
| [26. Slices and `str`](26-slices-and-str.md) | Borrowed views, slicing, string literals |

## Memory and ownership

| Page | What it covers |
| --- | --- |
| [5. Memory model](05-memory-model.md) | ORC, reference counting, the cycle collector, value layout |
| [11. Ownership and moves](11-ownership-and-moves.md) | Copy versus move, `Drop`, clone, partial moves |
| [12. References and borrowing](12-references-and-borrowing.md) | `&T`/`&mut T`, the alias checker, error codes |
| [14. Closures](14-closures.md) | Capture by value, storing and passing closures |

## Collections and iteration

| Page | What it covers |
| --- | --- |
| [15. Standard library](15-standard-library.md) | Modules, prelude, embedded sources |
| [19. Iterators](19-iterators.md) | `iter`/`iter_mut`/`into_iter`, adapters, terminals |
| [20. HashMap](20-hashmap.md) | Keys, lookup, insertion, iteration order |

## Programs, errors and boundaries

| Page | What it covers |
| --- | --- |
| [23. Modules](23-modules.md) | `mod`, `use`, visibility |
| [24. Packages](24-packages.md) | `lsaca.toml`, binary and library packages, path dependencies, package tests, build and run |
| [30. From and `?` conversion](30-from-try.md) | Error propagation and conversion |
| [31. Error codes](31-error-codes.md) | Every diagnostic code and where it is raised |
| [32. Unsafe code and C FFI](32-unsafe-and-ffi.md) | The escape hatch and the C ABI |

## Project and status

| Page | What it covers |
| --- | --- |
| [16. Roadmap](16-roadmap.md) | Release contracts and direction |
| [21. Benchmarks](21-benchmarks.md) | Workloads, methodology and results |
| [Deviations from Rust](deviations.md) | Deliberate differences, with reasons |
| [Known limitations](limitations.md) | What does not work yet, with workarounds |
| [Status traceability](../status-traceability.md) | Which claim is verified by which gate |

The [standard library reference](../stdlib/README.md) documents each module and
type separately. The [tutorial](../tutorial/README.md) teaches the same material
in learning order.
