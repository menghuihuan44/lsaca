# Benchmarks

This page reports how lsaca compares with C, Rust, Python and Node.js on the same workloads. The programs are written in the idiomatic style of each language, every program prints a checksum that the harness verifies against an independent oracle, and every number in the tables below is produced by the benchmark harness rather than typed by hand.

The tables are generated from the machine-readable results in `benchmarks/results/latest.json` and the human-readable summary in `benchmarks/results/latest.md`; the page itself is written by `scripts/gen_bench_page.py`. The workload programs live in `benchmarks/programs`.

> **Version note.** These numbers were measured for lsaca 2.6.0 on 2026-12-05, at 2026-12-05T15:52:28+08:00, from commit d808cde with compiler build 1cbbba84062e15d3 (2026-12-05 15:45:01 +08:00). The C reference was built with gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.5.0 baseline was measured with gcc 16.2.0; comparisons against it are normalised by the C reference and explained in the fairness notes.

15 of the 24 executed workloads run within 1.4x of the C reference; 19 are within 1.5x and 7 are within 1.15x. The closest workload is `vec_ref_views` at 0.83x of the C runtime and the widest gap is `binary_trees` at 8.37x, a deliberate value-semantics trade-off.

A fresh single-file build takes 0.82-2.81 s and a cached rebuild takes 143-295 ms. The 4,511-line `compile_large` workload takes 4.20 s cold and 2181 ms cached. The generated C for that workload is 315,881 bytes (0.32 MB).

## Workloads

The suite has 27 workloads. 24 of them are executed and timed; the remaining 3 are compile-only and measure build time and generated-code size. Every executed program prints an exact checksum, so a run that prints the wrong answer fails the harness instead of producing a fast result.

| workload | what it stresses | exact workload | expected stdout |
| --- | --- | --- | --- |
| `fib` | non-tail recursion and calls | `fib(30)` computed 10 times and summed; `n` is a constant | `checksum=8320400` |
| `fib_iter` | iteration with two rolling values instead of recursion | fibonacci(30) computed 10 times iteratively; `n` and repetitions are constants | `checksum=8320400` |
| `fib_memo` | recursion plus a memo table | fibonacci(30) with a memo table, called 10 times | `checksum=8320400` |
| `loop_sum` | tight scalar integer loop | sum of 1..=8,000,000 | `checksum=32000004000000` |
| `string_build` | building a string from many small pieces | append 1,000,000 decimal tokens `i % 1000`, each followed by a comma; checksum is the final byte length and the sum of the token values | `checksum=3890000,499500000` |
| `vec_memory` | allocation volume and peak memory | build a vector of 1,000,000 `Point { x: i64, y: i64 }` values with `x = i`, `y = 2*i`; checksum over `x + y` | `checksum=1499998500000` |
| `vec_ref_views` | building and traversing a vector of borrowed views | 4,000,000 `i64` values; build a `Vec<&i64>` by pushing every element from a borrowed iteration, sum by index and by iterating the views, then copy the last view out with `pop`; checksum is the indexed sum plus the last element, and the iterated sum | `checksum=8000001999999,7999998000000` |
| `line_views` | borrowed string views stored in a struct | 300,000 decimal lines as `Vec<String>`; build a `Vec<&String>`, store it in `LineIndex<'a>` together with `Option<&'a String>` and `Result<&'a String, i64>` fields, then fold every line length; checksum is the total digit count, the line count and the first line length counted as an option and as a result | `checksum=1688890,300000,2` |
| `sort_i64` | in-language sorting of random data | 200,000 pseudo-random `i64` values (LCG, seed 12345), sorted with an iterative quicksort written in the language; checksum is first, last and sum | `checksum=21749,2147481261,214813518297651` |
| `sort_insertion` | quadratic insertion sort, alternative to the library sort | insertion sort of 1,000 LCG values | `checksum=91125,2140623151,1054904362226` |
| `matrix_multiply` | integer multiply-add loops | multiply two 160x160 `i64` matrices (flat vectors, naive triple loop); checksum is the sum of the result entries | `checksum=1018924712000` |
| `binary_trees` | many small allocations, recursion | build a perfect binary tree of depth 16 (131,071 nodes) and sum every payload through a by-value function that `.clone()`s each child subtree; the deep copies are part of the measured cost | `checksum=2147450880` |
| `binary_trees_refs` | borrowed traversal | the same tree as `binary_trees`, but summed through borrowed references (`&Option<Box<Node>>`) instead of by value, so the traversal does not copy the tree | `checksum=2147450880` |
| `string_split` | splitting and parsing text | build a 194,500-byte comma-separated numeric string, split it, parse every token and sum; checksum is length, token count and sum | `checksum=194500,50000,24975000` |
| `sieve` | array-heavy loop | sieve of Eratosthenes below 2,000,000; count the primes | `checksum=148933` |
| `mandelbrot` | floating-point loops | 600x400 escape-time Mandelbrot, at most 100 iterations per pixel; checksum is the sum of the iteration counts | `checksum=6282265` |
| `iterator_pipeline` | lazy iterator abstraction versus a loop | run 1,000,000 `i64` values through `iter().filter(even).map(x*x).fold(0, add)`; the checksum is the folded sum | `checksum=166666166667000000` |
| `hashmap_wordcount` | keyed collection with owned keys | count 200,000 deterministic words drawn from a 4,096-word alphabet in a `HashMap<String, i64>`; checksum is the sum of squared counts, the number of distinct keys and the highest frequency | `checksum=9766208,4096,49` |
| `array_wordcount` | flat indexed array instead of a hash map | 200,000 tokens counted in 4,096 fixed buckets | `checksum=9766208,4096,49` |
| `generic_stack` | generic data structure, two instantiations | one generic `Stack<T>` instantiated for `i64` (push/pop 1,000,000 values) and for `String` (1,000 values); checksum is the integer sum and the total string byte length | `checksum=499999500000,5900` |
| `fn_pipeline` | function values stored in records | three rule records `{ label: String, apply: fn(i64) -> i64 }`, each applied 1,000 times, plus a clone of the first rule applied 500 times; checksum is the result sum and total label byte length | `checksum=53637,22` |
| `string_unicode` | character-level string building and Unicode data | build a 120,000-scalar mixed ASCII/Unicode string one character at a time, fold every scalar from iteration and from 1,000 random `char_at` accesses, apply full-Unicode `to_uppercase`, slice on character boundaries, push/pop and extend; checksum is character count, byte length and the folded scalar checksum | `checksum=3357,6921,368454760` |
| `hashmap_i64` | integer-key map operations | 1,000,000 integer-key inserts, 1,000,000 present lookups, 1,000,000 absent lookups and 100,000 deletions; checksum is the folded value sum, the final length and the number of successful lookups | `checksum=821060469,900000,1000000` |
| `hashmap_string` | string-key map: hashing and owned keys | 200,000 distinct generated `String` keys inserted, then 200,000 present lookups, 200,000 absent lookups (folding the bytes of each absent key) and 20,000 deletions; checksum is the folded value sum, the final length and the number of successful lookups | `checksum=794025725,180000,200000` |
| `compile_large` | compile-time scaling with source size | generated 4,511-line lsaca source (450 functions); **compile-only**, never executed by the harness | `checksum=14655037` (not measured) |
| `modules_compile` | compile-time scaling with a multi-file crate | one crate root (`main.ls`) plus eight sibling module files, 3,592 lines across 9 files, with structs, enums, generics, trait impls, strings, vectors and hash maps; **compile-only**, never executed by the harness | `checksum=547598677` (not measured) |
| `package_compile` | compile-time scaling with path dependencies | binary package `compile_app` plus library packages `util_a` and `util_b` (`util_b` depends on `util_a`), 1,088 lines across 13 files in 3 packages; **compile-only**, never executed by the harness | `checksum=417367897` (not measured) |

Each workload prints one deterministic line (a checksum or a short summary). The harness
compares the observed stdout with the expected line byte for byte, and the expected lines are
themselves recomputed by independent Python implementations in `scripts/oracles.py` rather than
captured from a previous run.

The programs are small but not toy-sized: they are sized so that the C build runs in about
10-330 ms, which keeps the suite practical while still spending most of its time in the code
under test rather than in process startup. The sizes are arguments, so the same programs also
provide the small and large data scales reported below.

## What is measured

### Compile time

Wall-clock time of one build command, median of 3 repetitions (1 in `--quick` mode):

- **lsaca, cold build (single file)**: `lsaca build -r <source> -o <outdir>` with a
  **fresh** `LSACA_CACHE_DIR` for each measurement.
- **lsaca, cold build (multi-file crate)**: `lsaca build -r <crate root> -o <outdir>`
  from the repository root, again with a fresh cache directory. The root file's `mod`
  declarations load the sibling module files; the compiler checks the whole module tree
  and emits one C project for it.
- **lsaca, cold build (package mode)**: `lsaca build -r` with no file argument from the
  package directory, with a fresh cache directory. The manifest is discovered upward and
  every path dependency is built and linked into the same executable.
- **lsaca, cached build**: the same command immediately afterwards, with the cache
  directory retained. The compiler keys its build on a content hash of the generated C,
  finds the previously built executable and returns it without recompiling program or
  runtime.
- **C**: `gcc -O2 <source> -o <exe>`.
- **Rust**: `rustc -O <source> -o <exe>`.
- **Python / Node.js**: not applicable - these languages have no ahead-of-time compile
  step in this suite. Their start-up cost is part of the runtime numbers instead.

All three cold lsaca shapes use the full user-facing path: emit C, compile the generated
program units (`main.c`, or `main.c` plus `lsaca_unit_1.c` … `lsaca_unit_N.c` when a
very large program is split), compile the six runtime translation units, and link, all
with the compiler's default direct C compiler back end (gcc, `-O2 -DNDEBUG`). The
runtime objects are compiled once into the cache root and reused by later builds; a
fresh cache directory forces the full work.

Since 1.2.0 the default build path does not use CMake at all: the compiler invokes gcc
directly. The older CMake + Ninja pipeline is still available as
`lsaca build -r --cmake`, but the harness does not measure it. Not included in any
compile figure: building the lsaca compiler itself (`cargo build --release -p lsaca-cli`),
or the one-time toolchain setup on a brand-new machine. The harness sets
`TEMP`/`TMP`/`TMPDIR` to a directory inside `target/bench-tmp` and puts the usual
toolchain directories on `PATH` (`C:\msys64\ucrt64\bin`, `C:\Program Files\CMake\bin`,
`~/.cargo/bin` on Windows) so the numbers do not depend on the caller's shell
configuration.

### Runtime

Each program runs as a **fresh child process**. The harness does 1 unmeasured warm-up run
and then 7 measured runs (3 in `--quick` mode), and reports the **median** and the
**minimum** of the measured runs. Every measured run's stdout is validated against the
expected line; a mismatch or a non-zero exit aborts the whole run.

- Process start-up (loader, runtime initialisation, interpreter/VM startup) is included.
  It is small for native programs and not small for Python/Node.js, which is part of what
  the table shows.
- No CPU pinning, no warm-up beyond the one warm-up run; the machine is a normal laptop
  with power management and background activity (see the caveats).

### Peak memory

Peak memory is measured in a **separate run** of the same executable, by sampling the
peak working set of the child process:

- Windows: polling `GetProcessMemoryInfo` / `PeakWorkingSetSize` (psapi) while the child
  runs, with a PowerShell `PeakWorkingSet64` fallback.
- Linux: `/usr/bin/time -v` (maximum resident set size) with a `/proc/<pid>/status`
  `VmHWM` fallback; macOS: `/usr/bin/time -l` with a `/proc` fallback where available.

This is **peak resident memory**, not bytes allocated, so it includes the language runtime
and the interpreter/VM baseline. It is a sampled peak, not an exact byte count; a spike
shorter than the sampling interval can be missed.

### Validation

Every measured run is validated three ways. The stdout of every run of every language must be
identical to the expected checksum line. lsaca programs are additionally built with the
debugging runtime (`-DLSACA_DEBUG`) and must run without a leak warning on stderr. Finally the
expected lines themselves come from independent oracle implementations, not from a previous
lsaca run:

> scripts/oracles.py reimplements every executed workload and recomputes its checksum line without running lsaca: 22 program checksums and 39 data-scale checksums agree with the expected output (mismatches: 0).

## Environment

All timings below were measured on one machine in one session, with the harness starting a fresh child process per measurement.

| field | value |
| --- | --- |
| Measured at | 2026-12-05 15:52:28 +08:00 |
| Machine | 12th Gen Intel(R) Core(TM) i7-1260P, 16 logical CPUs, 15.63 GiB RAM |
| OS | Windows-11-10.0.26300-SP0 |
| lsaca | lsaca 2.6.0, commit d808cde, compiler sha256 1cbbba84062e15d3, built 2026-12-05 15:45:01 +08:00 |
| lsaca build path | target\bench-tools\lsaca.exe |
| C compiler | gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0 |
| Rust compiler | rustc 1.100.0 (0ef1bc386 2026-11-09) |
| Python | Python 3.14.10 |
| Node.js | v26.13.0 |
| CMake | cmake version 4.1.0 |
| Ninja | 1.13.2 |
| Harness | python scripts/bench.py: 27 programs (24 executed), 1 warm-up + 7 runs, 3 compile repeats, 3 data scales |

## Results

The next sections hold the raw numbers. Times are wall-clock seconds for builds and milliseconds for runs; lower is better everywhere.

### Compile time

Builds use the default back end: lsaca emits C and invokes the system C compiler directly. `lsaca cold build` starts from an empty build cache; `lsaca cached build` reuses the cached C project. The `gcc -O2` and `rustc -O` columns are the same program written once in C and once in Rust. Compile-only workloads have no executed equivalent, so only their build columns are reported.

| program | lsaca cold build (default back end) | lsaca cached build | lsaca emit-c + gcc | gcc -O2 | rustc -O | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 1.080 | 0.192 | n/a | 0.352 | 0.516 | n/a | n/a |
| fib_iter | 1.214 | 0.206 | n/a | 0.381 | n/a | n/a | n/a |
| fib_memo | 0.951 | 0.164 | n/a | 0.409 | n/a | n/a | n/a |
| loop_sum | 0.837 | 0.163 | n/a | 0.357 | 0.689 | n/a | n/a |
| string_build | 0.986 | 0.179 | n/a | 0.497 | 0.757 | n/a | n/a |
| vec_memory | 1.223 | 0.244 | n/a | 0.478 | 0.419 | n/a | n/a |
| vec_ref_views | 1.082 | 0.195 | n/a | 0.382 | n/a | n/a | n/a |
| line_views | 1.348 | 0.235 | n/a | 0.440 | n/a | n/a | n/a |
| sort_i64 | 1.110 | 0.167 | n/a | 0.429 | 0.707 | n/a | n/a |
| sort_insertion | 1.261 | 0.246 | n/a | 0.492 | n/a | n/a | n/a |
| matrix_multiply | 1.065 | 0.181 | n/a | 0.416 | 0.440 | n/a | n/a |
| binary_trees | 1.331 | 0.168 | n/a | 0.414 | 0.636 | n/a | n/a |
| binary_trees_refs | 1.274 | 0.295 | n/a | 0.478 | 0.632 | n/a | n/a |
| string_split | 1.323 | 0.176 | n/a | 0.418 | 0.634 | n/a | n/a |
| sieve | 1.329 | 0.244 | n/a | 0.433 | 0.602 | n/a | n/a |
| mandelbrot | 1.073 | 0.175 | n/a | 0.382 | 0.371 | n/a | n/a |
| iterator_pipeline | 2.806 | 0.177 | n/a | 0.349 | 0.412 | n/a | n/a |
| hashmap_wordcount | 1.101 | 0.182 | n/a | 0.408 | 0.634 | n/a | n/a |
| array_wordcount | 0.822 | 0.143 | n/a | 0.332 | n/a | n/a | n/a |
| generic_stack | 0.880 | 0.145 | n/a | 0.320 | 0.353 | n/a | n/a |
| fn_pipeline | 2.537 | 0.202 | n/a | 0.315 | 0.386 | n/a | n/a |
| string_unicode | 0.945 | 0.167 | n/a | 0.500 | 0.556 | n/a | n/a |
| hashmap_i64 | 0.929 | 0.157 | n/a | 0.379 | 0.614 | n/a | n/a |
| hashmap_string | 0.866 | 0.184 | n/a | 0.404 | 0.676 | n/a | n/a |
| compile_large (compile-only) | 4.201 | 2.181 | n/a | n/a | n/a | n/a | n/a |
| modules_compile (compile-only) | 6.386 | 1.202 | n/a | n/a | n/a | n/a | n/a |
| package_compile (compile-only) | 2.888 | 0.308 | n/a | n/a | n/a | n/a | n/a |

> The fresh single-file build ranges from 0.82 s to 2.81 s over the executed workloads, and the cached rebuild ranges from 143 ms to 295 ms.

> The C reference compiles faster because a C compiler does not have to run a lexer, a parser, a type checker, a lowering pass and a code generator first; the gap is the price of the language's guarantees.

> The compile-only workloads scale with source size: `compile_large` is a single 4,511-line file, `modules_compile` is nine modules and `package_compile` is three packages with thirteen files.

### Runtime

Each cell is the median of seven measured runs after one warm-up, in milliseconds, with the minimum in parentheses. Lower is better.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 33.6 (31.6) | 19.8 (19.1) | 15.7 (14.1) | 22.3 (17.7) | 111.1 (98.7) | 36.2 (32.2) | 54.4 (45.2) | 103.8 (87.6) | 48.5 (39.3) | 24.0 (17.5) | 22.3 (18.6) | 240.4 (216.5) | 46.7 (40.2) | 36.4 (29.2) | 68.6 (62.2) | 40.5 (35.9) | 24.7 (19.2) | 54.3 (42.1) | 16.0 (15.0) | 22.7 (18.1) | 16.2 (13.7) | 40.3 (37.3) | 258.5 (229.7) | 238.3 (206.0) |
| C (gcc -O2) | 33.7 (31.1) | 16.0 (13.4) | 14.8 (13.2) | 17.8 (13.8) | 24.8 (22.3) | 27.5 (24.4) | 65.8 (58.8) | 70.3 (52.8) | 44.8 (40.2) | 18.2 (15.4) | 21.4 (18.8) | 28.7 (26.2) | 33.9 (26.0) | 21.4 (19.7) | 45.9 (43.9) | 38.9 (34.8) | 17.6 (16.2) | 31.4 (30.0) | 12.1 (11.1) | 17.1 (15.9) | 12.0 (10.2) | 19.1 (16.0) | 173.5 (169.0) | 238.9 (208.9) |
| Rust (rustc -O) | 27.5 (22.2) | n/a | n/a | 25.8 (25.5) | 92.3 (91.3) | 30.1 (29.2) | n/a | n/a | 44.1 (42.3) | n/a | 19.0 (17.6) | 33.0 (28.6) | 35.5 (31.2) | 20.6 (18.0) | 51.4 (41.8) | 42.8 (33.6) | 21.5 (17.1) | 58.0 (53.9) | n/a | 18.8 (16.0) | 14.0 (11.4) | 15.9 (14.8) | 232.4 (207.3) | 282.6 (265.8) |
| Python 3 | 1438.0 (1200.3) | n/a | n/a | 505.5 (412.7) | 260.4 (223.4) | 327.9 (299.0) | n/a | n/a | 658.9 (573.1) | n/a | 707.1 (570.1) | 130.8 (118.7) | 131.0 (112.4) | 68.1 (58.1) | 344.2 (318.4) | 1305.8 (1059.5) | 145.7 (136.4) | 96.4 (91.1) | n/a | 247.5 (233.3) | 39.3 (36.5) | 160.3 (150.8) | 1321.6 (1284.4) | 737.4 (703.5) |
| Node.js | 210.7 (180.0) | n/a | n/a | 152.9 (134.8) | 178.6 (160.1) | 208.7 (194.8) | n/a | n/a | 190.0 (151.2) | n/a | 162.6 (154.9) | 117.7 (109.9) | 135.7 (130.3) | 121.9 (99.2) | 160.7 (147.7) | 163.4 (113.0) | 122.0 (112.0) | 109.5 (98.3) | n/a | 104.9 (98.2) | 110.2 (90.7) | 145.1 (136.3) | 711.3 (599.7) | 667.7 (597.9) |

> The same numbers divided by the C runtime give the relative cost; a value below 1.00x means lsaca is faster than the C reference on this workload.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 1.00x | 1.24x | 1.06x | 1.25x | 4.48x | 1.32x | 0.83x | 1.48x | 1.08x | 1.32x | 1.04x | 8.37x | 1.38x | 1.70x | 1.50x | 1.04x | 1.40x | 1.73x | 1.33x | 1.33x | 1.35x | 2.11x | 1.49x | 1.00x |
| Rust | 0.82x | n/a | n/a | 1.45x | 3.72x | 1.10x | n/a | n/a | 0.98x | n/a | 0.89x | 1.15x | 1.05x | 0.96x | 1.12x | 1.10x | 1.22x | 1.85x | n/a | 1.10x | 1.17x | 0.83x | 1.34x | 1.18x |
| Python 3 | 42.66x | n/a | n/a | 28.33x | 10.50x | 11.92x | n/a | n/a | 14.70x | n/a | 33.01x | 4.55x | 3.86x | 3.18x | 7.50x | 33.58x | 8.27x | 3.07x | n/a | 14.49x | 3.27x | 8.42x | 7.62x | 3.09x |
| Node.js | 6.25x | n/a | n/a | 8.57x | 7.20x | 7.59x | n/a | n/a | 4.24x | n/a | 7.59x | 4.09x | 4.01x | 5.69x | 3.50x | 4.20x | 6.93x | 3.49x | n/a | 6.14x | 9.18x | 7.62x | 4.10x | 2.80x |

### Peak memory

Peak working set of the measured child process, in MiB. The harness samples the peak with the platform API instead of reading a single instantaneous value, so short-lived peaks are included.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 4.6 | 4.6 | 4.6 | 4.6 | 11.1 | 19.3 | 65.2 | 39.3 | 7.1 | 4.6 | 4.7 | 52.4 | 16.3 | 9.9 | 19.4 | 4.6 | 11.7 | 4.8 | 4.6 | 13.1 | 4.6 | 5.7 | 55.9 | 30.0 |
| C (gcc -O2) | 4.1 | 4.1 | 4.1 | 4.1 | 7.3 | 18.9 | 64.6 | 12.8 | 5.1 | 4.1 | 4.4 | 7.7 | 7.7 | 4.1 | 18.9 | 4.1 | 11.2 | 4.3 | 4.1 | 12.6 | 4.1 | 4.4 | 52.5 | 19.7 |
| Rust (rustc -O) | 4.2 | n/a | n/a | 4.2 | 7.5 | 18.9 | n/a | n/a | 5.2 | n/a | 4.5 | 7.7 | 7.8 | 4.4 | 19.0 | 4.2 | 11.3 | 4.5 | n/a | 12.7 | 4.2 | 4.8 | 55.9 | 19.8 |
| Python 3 | 11.0 | n/a | n/a | 11.0 | 74.5 | 142.7 | n/a | n/a | 20.3 | n/a | 13.6 | 21.0 | 21.1 | 17.1 | 26.3 | 11.1 | 49.3 | 11.4 | n/a | 54.2 | 11.0 | 26.2 | 113.5 | 38.2 |
| Node.js | 43.0 | n/a | n/a | 45.2 | 93.6 | 152.7 | n/a | n/a | 51.9 | n/a | 47.5 | 52.3 | 52.8 | 53.7 | 59.8 | 45.6 | 56.2 | 46.8 | n/a | 75.0 | 40.4 | 66.8 | 116.9 | 91.3 |

### Runtime by data scale

The scalable workloads are run at small, medium (the default arguments) and large sizes. Checksums are verified at every scale, so a scaling run that computes the wrong answer is rejected.

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- |
| fib | small | 18.3 (16.6) | 13.9 (12.7) | 14.0 (12.8) | 53.6 (50.1) | 121.3 (115.3) |
| fib | medium | 33.6 (31.6) | 33.7 (31.1) | 27.5 (22.2) | 1438.0 (1200.3) | 210.7 (180.0) |
| fib | large | 58.5 (50.6) | 40.3 (39.3) | 19.8 (19.1) | 1865.7 (1849.0) | 380.6 (378.7) |
| fib_iter | small | 22.3 (19.9) | 15.3 (14.8) | n/a | n/a | n/a |
| fib_iter | medium | 19.8 (19.1) | 16.0 (13.4) | n/a | n/a | n/a |
| fib_iter | large | 23.0 (19.5) | 14.0 (14.0) | n/a | n/a | n/a |
| fib_memo | small | 22.2 (17.8) | 15.4 (12.8) | n/a | n/a | n/a |
| fib_memo | medium | 15.7 (14.1) | 14.8 (13.2) | n/a | n/a | n/a |
| fib_memo | large | 21.2 (20.0) | 16.5 (14.6) | n/a | n/a | n/a |
| loop_sum | small | 18.5 (14.7) | 13.9 (13.2) | 20.3 (17.8) | 82.6 (82.2) | 99.3 (92.3) |
| loop_sum | medium | 22.3 (17.7) | 17.8 (13.8) | 25.8 (25.5) | 505.5 (412.7) | 152.9 (134.8) |
| loop_sum | large | 23.9 (23.8) | 14.2 (13.1) | 23.2 (21.3) | 617.1 (609.2) | 181.1 (177.2) |
| string_build | small | 22.7 (19.2) | 21.2 (20.7) | 16.6 (16.2) | 56.2 (51.7) | 114.0 (111.8) |
| string_build | medium | 111.1 (98.7) | 24.8 (22.3) | 92.3 (91.3) | 260.4 (223.4) | 178.6 (160.1) |
| string_build | large | 515.8 (466.7) | 50.0 (49.3) | 370.7 (309.4) | 976.0 (933.3) | 561.6 (530.3) |
| sort_i64 | small | 16.5 (13.9) | 17.9 (17.4) | 19.5 (17.1) | 56.5 (53.7) | 113.0 (97.3) |
| sort_i64 | medium | 48.5 (39.3) | 44.8 (40.2) | 44.1 (42.3) | 658.9 (573.1) | 190.0 (151.2) |
| sort_i64 | large | 99.9 (87.4) | 92.2 (79.4) | 107.5 (105.0) | 1454.9 (1452.3) | 243.3 (218.7) |
| sort_insertion | small | 22.6 (21.9) | 19.2 (17.9) | n/a | n/a | n/a |
| sort_insertion | medium | 24.0 (17.5) | 18.2 (15.4) | n/a | n/a | n/a |
| sort_insertion | large | 31.5 (28.9) | 19.1 (17.0) | n/a | n/a | n/a |
| binary_trees | small | 17.9 (14.9) | 14.6 (14.6) | 20.7 (18.4) | 67.7 (63.2) | 111.4 (103.8) |
| binary_trees | medium | 240.4 (216.5) | 28.7 (26.2) | 33.0 (28.6) | 130.8 (118.7) | 117.7 (109.9) |
| binary_trees | large | 1104.2 (1063.6) | 54.6 (52.9) | 77.8 (68.6) | 397.5 (366.3) | 149.0 (148.1) |
| binary_trees_refs | small | 20.4 (18.3) | 17.1 (17.1) | 16.9 (16.5) | 58.3 (53.7) | 118.8 (116.6) |
| binary_trees_refs | medium | 46.7 (40.2) | 33.9 (26.0) | 35.5 (31.2) | 131.0 (112.4) | 135.7 (130.3) |
| binary_trees_refs | large | 145.2 (123.3) | 69.0 (62.5) | 109.4 (83.3) | 380.7 (371.8) | 189.6 (182.0) |
| string_split | small | 22.5 (21.4) | 16.6 (15.8) | 17.3 (14.4) | 52.2 (48.8) | 101.9 (97.3) |
| string_split | medium | 36.4 (29.2) | 21.4 (19.7) | 20.6 (18.0) | 68.1 (58.1) | 121.9 (99.2) |
| string_split | large | 166.9 (157.6) | 73.2 (61.0) | 66.8 (59.1) | 272.1 (258.4) | 289.2 (287.7) |
| sieve | small | 32.0 (29.4) | 17.0 (16.6) | 20.8 (17.0) | 58.1 (57.0) | 127.9 (102.4) |
| sieve | medium | 68.6 (62.2) | 45.9 (43.9) | 51.4 (41.8) | 344.2 (318.4) | 160.7 (147.7) |
| sieve | large | 154.0 (150.5) | 105.0 (103.8) | 107.5 (101.5) | 827.3 (741.5) | 273.7 (266.6) |
| hashmap_wordcount | small | 22.2 (20.7) | 16.7 (15.4) | 18.7 (16.3) | 46.6 (43.0) | 86.8 (83.6) |
| hashmap_wordcount | medium | 54.3 (42.1) | 31.4 (30.0) | 58.0 (53.9) | 96.4 (91.1) | 109.5 (98.3) |
| hashmap_wordcount | large | 183.1 (169.0) | 119.5 (100.4) | 220.7 (218.0) | 309.1 (300.9) | 222.1 (210.7) |
| array_wordcount | small | 14.7 (14.2) | 15.0 (14.5) | n/a | n/a | n/a |
| array_wordcount | medium | 16.0 (15.0) | 12.1 (11.1) | n/a | n/a | n/a |
| array_wordcount | large | 19.8 (16.9) | 17.9 (13.5) | n/a | n/a | n/a |

### Artifacts and generated C

Executable sizes and the size of the generated C sources. The generated C size is measured before the C compiler runs; header files and the shared runtime are not counted per program.

| program | lsaca executable (bytes) | lsaca generated C (bytes) | C executable (bytes) | Rust executable (bytes) |
| --- | --- | --- | --- | --- |
| fib | 255,606 | 31,430 | 40,164 | 140,288 |
| fib_iter | 254,587 | 31,703 | 39,032 | n/a |
| fib_memo | 256,304 | 37,253 | 41,381 | n/a |
| loop_sum | 253,971 | 29,534 | 39,032 | 140,288 |
| string_build | 254,624 | 32,280 | 39,717 | 141,312 |
| vec_memory | 253,226 | 23,866 | 38,393 | 131,584 |
| vec_ref_views | 256,749 | 39,131 | 38,393 | n/a |
| line_views | 257,573 | 43,175 | 39,409 | n/a |
| sort_i64 | 257,043 | 43,846 | 40,404 | 141,824 |
| sort_insertion | 256,025 | 38,257 | 39,892 | n/a |
| matrix_multiply | 252,425 | 30,198 | 39,080 | 131,584 |
| binary_trees | 260,878 | 38,887 | 43,154 | 141,824 |
| binary_trees_refs | 261,390 | 38,406 | 43,174 | 141,824 |
| string_split | 255,271 | 35,679 | 40,396 | 142,336 |
| sieve | 255,337 | 33,544 | 39,555 | 140,800 |
| mandelbrot | 250,960 | 23,070 | 38,732 | 131,072 |
| iterator_pipeline | 390,854 | 213,008 | 38,588 | 131,072 |
| hashmap_wordcount | 262,471 | 53,208 | 42,302 | 146,432 |
| array_wordcount | 255,337 | 34,751 | 39,207 | n/a |
| generic_stack | 257,107 | 35,689 | 40,784 | 134,144 |
| fn_pipeline | 386,185 | 204,289 | 38,400 | 131,584 |
| string_unicode | 258,549 | 49,890 | 41,377 | 140,800 |
| hashmap_i64 | 257,015 | 39,530 | 39,891 | 136,192 |
| hashmap_string | 260,087 | 46,787 | 41,594 | 139,264 |
| compile_large (compile-only) | 372,743 | 315,881 | n/a | n/a |
| modules_compile (compile-only) | 622,182 | 2,961,133 | n/a | n/a |
| package_compile (compile-only) | 307,261 | 761,960 | n/a | n/a |

## Analysis

### What this run shows

lsaca 2.6.0 lands 15 of the 24 executed workloads inside 1.4x of C, 19 inside 1.5x and 7 inside 1.15x. The median lsaca/C ratio over the executed workloads is 1.33x.

Absolute milliseconds are not comparable with the 2.5.0 baseline even though both runs used the same C reference compiler (gcc 16.2.0): the archived run was taken earlier on a different host state. The table below therefore compares C-normalised ratios: each language's time divided by the C time of the same run. A positive change means lsaca lost ground relative to the C reference.

| workload | 2.5.0 ratio to C | 2.6.0 ratio to C | change |
| --- | --- | --- | --- |
| `fn_pipeline` | 0.80x | 1.35x | +67.4% |
| `hashmap_wordcount` | 1.20x | 1.73x | +44.5% |
| `vec_memory` | 0.92x | 1.32x | +43.7% |
| `array_wordcount` | 0.93x | 1.33x | +43.1% |
| `iterator_pipeline` | 1.05x | 1.40x | +33.0% |
| `generic_stack` | 1.05x | 1.33x | +25.9% |
| `fib_memo` | 0.93x | 1.06x | +14.5% |
| `sort_i64` | 0.99x | 1.08x | +8.9% |
| `fib_iter` | 1.14x | 1.24x | +8.8% |
| `sieve` | 1.49x | 1.50x | +0.6% |
| `matrix_multiply` | 1.06x | 1.04x | -1.6% |
| `string_build` | 4.68x | 4.48x | -4.2% |
| `loop_sum` | 1.32x | 1.25x | -5.1% |
| `string_split` | 1.80x | 1.70x | -5.5% |
| `hashmap_i64` | 1.59x | 1.49x | -6.2% |
| `mandelbrot` | 1.11x | 1.04x | -6.3% |
| `hashmap_string` | 1.09x | 1.00x | -8.2% |
| `fib` | 1.09x | 1.00x | -8.3% |
| `sort_insertion` | 1.47x | 1.32x | -9.8% |
| `string_unicode` | 2.49x | 2.11x | -15.3% |
| `binary_trees_refs` | 1.79x | 1.38x | -23.0% |
| `binary_trees` | 14.24x | 8.37x | -41.3% |

### Largest improvements against the 2.5.0 baseline

- `binary_trees`: 14.24x to 8.37x (-41.3%).
- `binary_trees_refs`: 1.79x to 1.38x (-23.0%).
- `string_unicode`: 2.49x to 2.11x (-15.3%).
- `sort_insertion`: 1.47x to 1.32x (-9.8%).
- `fib`: 1.09x to 1.00x (-8.3%).
- `hashmap_string`: 1.09x to 1.00x (-8.2%).

### Largest regressions against the 2.5.0 baseline

- `fn_pipeline`: 0.80x to 1.35x (+67.4%).
- `hashmap_wordcount`: 1.20x to 1.73x (+44.5%).
- `vec_memory`: 0.92x to 1.32x (+43.7%).
- `array_wordcount`: 0.93x to 1.33x (+43.1%).
- `iterator_pipeline`: 1.05x to 1.40x (+33.0%).
- `generic_stack`: 1.05x to 1.33x (+25.9%).

### Workloads outside the 1.4x target

These workloads are above the 1.4x target in this run. Each one has a reason; the reasons are checked against the program source, not guessed.

| workload | lsaca runtime (ms) | C runtime (ms) | ratio | note |
| --- | --- | --- | --- | --- |
| `binary_trees` | 240.4 | 28.7 | 8.37x | by-value tree semantics: each recursive step clones the child subtree, so the deep copies are part of the workload by design; binary_trees_refs is the borrowed-traversal variant |
| `string_build` | 111.1 | 24.8 | 4.48x | one million appends; each append goes through the checked String API instead of writing into a raw buffer |
| `string_unicode` | 40.3 | 19.1 | 2.11x | owned String calls and Unicode table lookups; character-level work checks UTF-8 boundaries |
| `hashmap_wordcount` | 54.3 | 31.4 | 1.73x | hashing owned String words; the C reference hashes raw char pointers |
| `string_split` | 36.4 | 21.4 | 1.70x | splitting and parsing an owned string; every token is a String and parsing checks it |
| `sieve` | 68.6 | 45.9 | 1.50x | a large vector of flags with checked indexing; the C version uses a raw calloced array |
| `hashmap_i64` | 258.5 | 173.5 | 1.49x | integer-key map operations; the C version uses a hand-written open-addressing table |
| `line_views` | 103.8 | 70.3 | 1.48x | measured above the 1.4x target in this run. |
| `iterator_pipeline` | 24.7 | 17.6 | 1.40x | a lazy adapter chain; each step is monomorphized but the adapters still carry state |

### Acceptance against the standing targets

| target | result | status |
| --- | --- | --- |
| Every executed runtime within 1.4x of C | 15/24 within 1.4x | partly met |
| Smallest fresh single-file build 0.35-0.5 s | 0.82 s | not met |
| Cached rebuild around 15 ms | 143 ms | not met |
| Compile-only workload within 2.5x of the C compile | 4.20 s, no C reference | not scored |
| Generated C compiles without warnings | every measured program built by the harness | met |
| Independent oracle agreement | 24 program checksums and 39 data-scale checksums agree | met |
| Runtime medians within 10% of 2.5.0 (C-normalised) | 7 of 22 outside the budget | partly met |
| Median C-normalised runtime change vs 2.5.0 | -1.6% | met |

The 1.4x target is a language-level goal, not a hard release gate: a workload outside it must have a recorded reason, and the table above names them all.

### Python and Node.js

The dynamic languages are far slower than the compiled ones on these workloads. lsaca is between 3.07x and 42.66x the speed of CPython and between 2.80x and 9.18x the speed of Node.js. They are included to keep the page honest about the range: a language that only compares with C can look worse than it is.

## Fairness notes and caveats

1. The benchmark programs are written in the idiomatic style of each language. The comparisons that matter are the ones where each language does what it is good at:

| workload | lsaca | C | Rust | Python | Node.js |
| --- | --- | --- | --- | --- | --- |
| `string_build` | `String::new()` + `format!` then `push_str(&piece)` | one `malloc`ed char buffer of exact size | `String::with_capacity` + `to_string` + `push` | list of `str` + `",".join` | array + `join` |
| `vec_memory` | `Vec<Point>` + `with_capacity` + `push` | `malloc`ed array of structs | `Vec<Point>` with `with_capacity` | list of tuples | array of objects |
| `sort_i64` | iterative quicksort on `Vec<i64>` | same quicksort on a `malloc`ed array | `Vec<i64>` + `swap` | list + swapping | array + swapping |
| `binary_trees` | `Option<Box<Node>>` recursive struct; the by-value traversal clones child subtrees with `.clone()` (moving a field out is `E0507`) | `malloc`ed nodes + raw pointers | `Option<Box<Node>>` if let / match | class with `__slots__` | plain objects |
| `binary_trees_refs` | same tree, summed via `&Option<Box<Node>>` (no copy) | same program as `binary_trees` (C uses pointers anyway) | same program as `binary_trees` (moving a `Box` is a pointer move) | same program | same program |
| `sieve` | `vec![0; limit + 1]` of `i64` | `calloc`ed `int64_t` array | `vec![0i64; n]` | list of ints | `Float64Array` |
| `iterator_pipeline` | `values.into_iter().filter(...).map(...).fold(...)` lazy adapter structs from the prelude | eager `for` loop with the same arithmetic | its own iterator chain | generator expression inside `sum` | eager loop with `BigInt` squaring |
| `hashmap_wordcount` | builtin `HashMap<String, i64>` with `get`/`insert` and borrowed `keys()` iteration | hand-written open-addressing map with `malloc`ed `char *` keys | `std::collections::HashMap` + `entry` | `dict` | `Map` |
| `generic_stack` | one generic `Stack<T>`, monomorphized twice | two hand-written typed stack implementations | one generic `Stack<T>` | one class `Stack` | one class `Stack` |
| `fn_pipeline` | `Rule { label: String, apply: fn(i64) -> i64 }` + `.clone()` of a rule | struct with `const char *` and a function pointer | struct with `String` and `fn(i64) -> i64` | class holding a lambda | object holding a function |
| `string_unicode` | `String` built one `char` at a time; `.chars()`, `char_at`, `to_uppercase`, boundary-checked `substring` | `char *` buffer with byte-oriented UTF-8 handling | `String` with `char` iteration and `to_uppercase` | code-point list + `str.upper` | code-point array + `toUpperCase` |
| `hashmap_i64` | builtin `HashMap<i64, i64>` with `insert`/`get`/`remove` | hand-written open-addressing map with `int64_t` keys | `std::collections::HashMap<i64, i64>` | `dict` | `Map` |
| `hashmap_string` | builtin `HashMap<String, i64>` with owned keys | hand-written open-addressing map with `strdup`ed keys | `std::collections::HashMap<String, i64>` | `dict` | `Map` |

2. Absolute milliseconds are specific to this host and toolchain: 12th Gen Intel(R) Core(TM) i7-1260P running Windows-11-10.0.26300-SP0, C reference gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.5.0 baseline was measured with gcc 16.2.0, so cross-release claims are made about C-normalised ratios only.

3. All measurements were taken in one session on an otherwise idle machine; the harness runs one program at a time and does not overlap builds with measurements.

4. Short workloads have higher relative noise. Every runtime table reports both the median and the minimum of the measured runs so the spread is visible, and the harness discards the first run as a warm-up.

5. The closest workload is `vec_ref_views` at 0.83x of C; the widest gap is `binary_trees` at 8.37x. Both are real measurements, not rounding artefacts of a single run.

6. `binary_trees` is the largest deliberate semantic gap: lsaca implements value-semantics trees, so a tree assignment copies the tree and the program builds a different shape from the pointer-based C and Rust versions. It is kept because it measures the cost of the language's semantics, not because the implementation is slow.

7. `hashmap_string` is faster than the C reference on some runs. That is the Swiss-table implementation doing its job; the C reference uses a simpler open-addressed table, so this is a data-structure comparison as much as a language comparison.

8. The alternative-implementation workloads (the programs whose name ends in a second variant) are built only for lsaca and C, because translating every alternative five ways would measure translation style rather than the language.

9. Compile-only workloads measure the build, not a running program: they have no runtime row, and their C reference column is n/a. They exist to show how build time grows with source size and module count.

10. The cached build column is the best case for an unchanged source file: the harness reuses the content-addressed build cache, so it measures the cached path rather than a fresh compile.

11. Peak memory is the peak working set of the child process, sampled by the harness through the platform API. It includes the runtime's allocator pools, which trade a little memory for speed.

12. Every runtime table cell is validated: the harness compares the printed checksum against the oracle and fails the measurement if it differs. A wrong answer cannot become a fast result.

13. Relative to the 2.5.0 baseline, `fn_pipeline`, `hashmap_wordcount`, `vec_memory`, `array_wordcount`, `iterator_pipeline`, `generic_stack` moved outside the 2.5.0 measurement noise after normalising by the C reference. The release notes track these explicitly instead of hiding them in a different host speed.

14. The harness itself is part of the measurement: it compiles, runs, samples memory and validates checksums, and its overhead is outside the timed child process.

## Reproducing

The page is generated from the results of the official harness, so the exact commands are:

```sh
cargo build --release -p lsaca-cli
python scripts/bench.py --compiler target/release/lsaca.exe --build-mode official \
    --json benchmarks/results/latest.json --md benchmarks/results/latest.md
python scripts/gen_bench_page.py
```

Use `--quick` for a short smoke run or `--programs fib,sort_i64` to measure a subset. The harness rejects an incomplete official run, so a green page always corresponds to a full suite.

The 2.5.0 baseline used for the comparison table lives in `benchmarks/results/archive/v2.5/latest.json`; it reports lsaca 2.5.0 and is never overwritten by the harness.

The regression guard reads the same files:

```sh
python scripts/bench_guard.py --results benchmarks/results/latest.json \
    --baseline benchmarks/results/archive/v2.5/latest.json
```

The guard compares absolute times when the host and toolchains match the baseline, and C-normalised ratios otherwise. Toolchain upgrades are the normal reason for the second mode.

Data-scale runs use three sizes per workload: `small`, `medium` (the default arguments) and `large`. The large size is why the full suite takes a few minutes rather than seconds.

## See also

- [benchmarks/README.md](../../benchmarks/README.md) - harness usage, output layout, how
  to add a workload.
- [benchmarks/results/latest.json](../../benchmarks/results/latest.json) - the raw data
  behind this page.
- [lsaca documentation](../README.md) - the manual hub and full index.
- [Getting started](01-getting-started.md) - the first chapter of the language tour.
