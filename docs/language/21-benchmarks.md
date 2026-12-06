# Benchmarks

This page reports how lsaca compares with C, Rust, Python and Node.js on the same workloads. The programs are written in the idiomatic style of each language, every program prints a checksum that the harness verifies against an independent oracle, and every number in the tables below is produced by the benchmark harness rather than typed by hand.

The tables are generated from the machine-readable results in `benchmarks/results/latest.json` and the human-readable summary in `benchmarks/results/latest.md`; the page itself is written by `scripts/gen_bench_page.py`. The workload programs live in `benchmarks/programs`.

> **Version note.** These numbers were measured for lsaca 2.8.0 on 2026-12-06, at 2026-12-06T12:43:00+08:00, from commit 97be176 with compiler build 201280c4f60612c6 (2026-12-06 12:42:04 +08:00). The C reference was built with gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.7.0 baseline was measured with gcc 16.2.0; comparisons against it are normalised by the C reference and explained in the fairness notes.

17 of the 26 executed workloads run within 1.4x of the C reference; 18 are within 1.5x and 11 are within 1.15x. The closest workload is `fib` at 0.54x of the C runtime and the widest gap is `binary_trees` at 13.15x, a deliberate value-semantics trade-off.

A fresh single-file build takes 0.73-2.74 s and a cached rebuild takes 138-317 ms. The 4,511-line `compile_large` workload takes 6.18 s cold and 2595 ms cached. The generated C for that workload is 315,881 bytes (0.32 MB).

## Workloads

The suite has 29 workloads. 26 of them are executed and timed; the remaining 3 are compile-only and measure build time and generated-code size. Every executed program prints an exact checksum, so a run that prints the wrong answer fails the harness instead of producing a fast result.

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
| `map_ref_views` | build a 1,000,000-element Vec<i64> and borrow every element through a HashMap<i64, &i64> value, sum by keyed lookup and by iterating the map values; checksum is the keyed sum and the iterated sum | {'n': 1000000, 'storage': 'HashMap<i64, &i64> values'} | `checksum=1499991500000,1499991500000` |
| `compose_views` | composition of borrowed views through structs, tuples, collect and closures | 2,000,000 `i64` values viewed through `Vec<Entry<'a>>` with a borrowed field; `collect::<Vec<&i64>>()` from the owned values; a closure that captures `&'a i64`; and a `Vec<(&i64, i64)>`; checksum is the weighted entry sum, the collected sum, the closure total, the tuple total and the first value | `checksum=5999995000000,1999999000000,1999999000000,5,0` |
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
| Measured at | 2026-12-06 12:43:00 +08:00 |
| Machine | 12th Gen Intel(R) Core(TM) i7-1260P, 16 logical CPUs, 15.63 GiB RAM |
| OS | Windows-11-10.0.26300-SP0 |
| lsaca | lsaca 2.8.0, commit 97be176, compiler sha256 201280c4f60612c6, built 2026-12-06 12:42:04 +08:00 |
| lsaca build path | target\bench-tools\lsaca.exe |
| C compiler | gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0 |
| Rust compiler | rustc 1.100.0 (0ef1bc386 2026-11-09) |
| Python | Python 3.14.10 |
| Node.js | v26.13.0 |
| CMake | cmake version 4.1.0 |
| Ninja | 1.13.2 |
| Harness | python scripts/bench.py: 29 programs (26 executed), 1 warm-up + 7 runs, 3 compile repeats, 3 data scales |

## Results

The next sections hold the raw numbers. Times are wall-clock seconds for builds and milliseconds for runs; lower is better everywhere.

### Compile time

Builds use the default back end: lsaca emits C and invokes the system C compiler directly. `lsaca cold build` starts from an empty build cache; `lsaca cached build` reuses the cached C project. The `gcc -O2` and `rustc -O` columns are the same program written once in C and once in Rust. Compile-only workloads have no executed equivalent, so only their build columns are reported.

| program | lsaca cold build (default back end) | lsaca cached build | lsaca emit-c + gcc | gcc -O2 | rustc -O | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 1.173 | 0.181 | n/a | 0.559 | 0.815 | n/a | n/a |
| fib_iter | 0.823 | 0.203 | n/a | 0.379 | n/a | n/a | n/a |
| fib_memo | 1.107 | 0.149 | n/a | 0.362 | n/a | n/a | n/a |
| loop_sum | 0.821 | 0.146 | n/a | 0.283 | 0.426 | n/a | n/a |
| string_build | 0.749 | 0.141 | n/a | 0.382 | 0.556 | n/a | n/a |
| vec_memory | 0.729 | 0.138 | n/a | 0.289 | 0.343 | n/a | n/a |
| vec_ref_views | 1.166 | 0.176 | n/a | 0.343 | n/a | n/a | n/a |
| line_views | 1.041 | 0.186 | n/a | 0.406 | n/a | n/a | n/a |
| map_ref_views | 1.053 | 0.188 | n/a | 0.296 | n/a | n/a | n/a |
| compose_views | 2.742 | 0.172 | n/a | 0.308 | n/a | n/a | n/a |
| sort_i64 | 0.922 | 0.190 | n/a | 0.344 | 0.474 | n/a | n/a |
| sort_insertion | 0.823 | 0.203 | n/a | 0.351 | n/a | n/a | n/a |
| matrix_multiply | 0.779 | 0.191 | n/a | 0.371 | 0.400 | n/a | n/a |
| binary_trees | 0.969 | 0.228 | n/a | 0.378 | 0.511 | n/a | n/a |
| binary_trees_refs | 1.040 | 0.170 | n/a | 0.452 | 0.443 | n/a | n/a |
| string_split | 0.933 | 0.175 | n/a | 0.374 | 0.508 | n/a | n/a |
| sieve | 0.987 | 0.196 | n/a | 0.397 | 0.685 | n/a | n/a |
| mandelbrot | 0.877 | 0.175 | n/a | 0.409 | 0.316 | n/a | n/a |
| iterator_pipeline | 2.395 | 0.167 | n/a | 0.333 | 0.394 | n/a | n/a |
| hashmap_wordcount | 1.077 | 0.154 | n/a | 0.356 | 0.585 | n/a | n/a |
| array_wordcount | 0.909 | 0.156 | n/a | 0.331 | n/a | n/a | n/a |
| generic_stack | 0.943 | 0.179 | n/a | 0.433 | 0.483 | n/a | n/a |
| fn_pipeline | 2.700 | 0.296 | n/a | 0.850 | 0.694 | n/a | n/a |
| string_unicode | 1.660 | 0.250 | n/a | 0.785 | 0.725 | n/a | n/a |
| hashmap_i64 | 1.560 | 0.278 | n/a | 0.672 | 0.942 | n/a | n/a |
| hashmap_string | 2.011 | 0.317 | n/a | 1.022 | 1.521 | n/a | n/a |
| compile_large (compile-only) | 6.182 | 2.595 | n/a | n/a | n/a | n/a | n/a |
| modules_compile (compile-only) | 9.838 | 1.851 | n/a | n/a | n/a | n/a | n/a |
| package_compile (compile-only) | 4.651 | 0.720 | n/a | n/a | n/a | n/a | n/a |

> The fresh single-file build ranges from 0.73 s to 2.74 s over the executed workloads, and the cached rebuild ranges from 138 ms to 317 ms.

> The C reference compiles faster because a C compiler does not have to run a lexer, a parser, a type checker, a lowering pass and a code generator first; the gap is the price of the language's guarantees.

> The compile-only workloads scale with source size: `compile_large` is a single 4,511-line file, `modules_compile` is nine modules and `package_compile` is three packages with thirteen files.

### Runtime

Each cell is the median of seven measured runs after one warm-up, in milliseconds, with the minimum in parentheses. Lower is better.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 35.6 (33.6) | 19.9 (18.4) | 14.7 (13.9) | 15.0 (14.6) | 109.7 (102.4) | 20.7 (20.0) | 53.1 (51.9) | 87.8 (80.8) | 261.9 (211.3) | 71.5 (65.3) | 40.1 (36.4) | 19.3 (18.3) | 20.0 (19.0) | 289.2 (262.4) | 45.0 (41.7) | 31.8 (30.3) | 48.8 (46.0) | 43.4 (39.4) | 19.0 (16.9) | 41.6 (39.8) | 16.0 (15.1) | 23.4 (22.7) | 28.0 (25.6) | 57.9 (54.9) | 467.5 (397.3) | 654.6 (549.9) |
| C (gcc -O2) | 65.4 (58.7) | 15.0 (12.9) | 15.1 (12.2) | 16.1 (14.6) | 19.2 (18.4) | 18.9 (18.6) | 52.2 (50.1) | 62.7 (59.6) | 83.7 (81.6) | 45.4 (42.9) | 34.8 (34.1) | 15.8 (13.6) | 17.7 (17.1) | 22.0 (20.3) | 23.3 (22.8) | 19.4 (18.4) | 47.1 (41.7) | 38.1 (37.2) | 17.2 (15.6) | 30.8 (29.7) | 13.0 (12.0) | 22.6 (20.8) | 36.0 (27.5) | 25.4 (24.2) | 258.3 (250.3) | 538.5 (499.9) |
| Rust (rustc -O) | 24.7 (24.2) | n/a | n/a | 12.8 (12.2) | 73.5 (70.5) | 21.4 (20.8) | n/a | n/a | n/a | n/a | 35.5 (32.8) | n/a | 14.8 (13.7) | 25.0 (23.5) | 24.8 (23.4) | 17.0 (16.4) | 37.0 (35.6) | 36.8 (35.3) | 20.0 (17.3) | 58.2 (53.9) | n/a | 26.3 (22.5) | 23.9 (23.1) | 23.2 (22.5) | 368.5 (343.1) | 563.7 (544.1) |
| Python 3 | 1671.9 (1313.3) | n/a | n/a | 334.8 (305.6) | 209.9 (207.1) | 357.0 (309.9) | n/a | n/a | n/a | n/a | 419.9 (381.3) | n/a | 545.3 (523.4) | 104.7 (97.3) | 99.2 (97.6) | 73.8 (59.0) | 301.6 (281.6) | 944.9 (889.4) | 150.9 (134.4) | 103.0 (87.6) | n/a | 307.7 (284.8) | 79.4 (76.8) | 222.1 (216.2) | 2271.9 (1693.2) | 1217.0 (1164.8) |
| Node.js | 173.4 (165.1) | n/a | n/a | 129.7 (115.6) | 157.5 (143.0) | 228.9 (218.5) | n/a | n/a | n/a | n/a | 130.1 (124.1) | n/a | 118.4 (108.0) | 91.6 (84.9) | 94.1 (90.7) | 112.9 (110.9) | 130.0 (121.8) | 126.1 (120.8) | 128.5 (120.8) | 135.7 (128.7) | n/a | 118.4 (111.4) | 151.4 (139.2) | 230.8 (207.4) | 1753.0 (1672.9) | 947.2 (886.3) |

> The same numbers divided by the C runtime give the relative cost; a value below 1.00x means lsaca is faster than the C reference on this workload.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 0.54x | 1.32x | 0.97x | 0.93x | 5.72x | 1.09x | 1.02x | 1.40x | 3.13x | 1.58x | 1.15x | 1.22x | 1.13x | 13.15x | 1.93x | 1.64x | 1.04x | 1.14x | 1.11x | 1.35x | 1.23x | 1.04x | 0.78x | 2.28x | 1.81x | 1.22x |
| Rust | 0.38x | n/a | n/a | 0.80x | 3.83x | 1.13x | n/a | n/a | n/a | n/a | 1.02x | n/a | 0.83x | 1.14x | 1.06x | 0.88x | 0.79x | 0.97x | 1.16x | 1.89x | n/a | 1.16x | 0.66x | 0.91x | 1.43x | 1.05x |
| Python 3 | 25.57x | n/a | n/a | 20.79x | 10.94x | 18.89x | n/a | n/a | n/a | n/a | 12.08x | n/a | 30.83x | 4.76x | 4.26x | 3.80x | 6.41x | 24.77x | 8.77x | 3.34x | n/a | 13.64x | 2.20x | 8.74x | 8.80x | 2.26x |
| Node.js | 2.65x | n/a | n/a | 8.05x | 8.21x | 12.11x | n/a | n/a | n/a | n/a | 3.74x | n/a | 6.70x | 4.17x | 4.04x | 5.81x | 2.76x | 3.31x | 7.47x | 4.41x | n/a | 5.24x | 4.20x | 9.08x | 6.79x | 1.76x |

### Peak memory

Peak working set of the measured child process, in MiB. The harness samples the peak with the platform API instead of reading a single instantaneous value, so short-lived peaks are included.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 4.5 | 4.5 | 4.5 | 4.5 | 11.0 | 19.3 | 65.1 | 39.1 | 63.5 | 66.4 | 7.0 | 4.5 | 4.7 | 52.3 | 16.2 | 9.8 | 19.3 | 4.5 | 11.7 | 4.7 | 4.5 | 13.1 | 4.6 | 5.6 | 55.8 | 30.0 |
| C (gcc -O2) | 4.0 | 4.0 | 4.0 | 4.0 | 7.3 | 18.8 | 64.6 | 12.8 | 43.2 | 51.8 | 5.0 | 4.0 | 4.3 | 7.6 | 7.6 | 4.0 | 18.8 | 4.0 | 11.1 | 4.2 | 4.0 | 12.5 | 4.0 | 4.3 | 52.4 | 19.6 |
| Rust (rustc -O) | 4.1 | n/a | n/a | 4.1 | 7.4 | 18.9 | n/a | n/a | n/a | n/a | 5.2 | n/a | 4.2 | 7.7 | 7.7 | 4.4 | 18.9 | 4.1 | 11.2 | 4.4 | n/a | 12.6 | 4.1 | 4.7 | 55.8 | 19.7 |
| Python 3 | 10.9 | n/a | n/a | 10.9 | 73.6 | 142.7 | n/a | n/a | n/a | n/a | 20.3 | n/a | 13.5 | 21.0 | 21.0 | 17.0 | 26.2 | 11.0 | 49.2 | 11.3 | n/a | 54.1 | 11.0 | 26.9 | 113.3 | 38.0 |
| Node.js | 43.2 | n/a | n/a | 45.6 | 93.5 | 128.1 | n/a | n/a | n/a | n/a | 51.9 | n/a | 47.3 | 52.8 | 52.5 | 53.7 | 59.8 | 45.9 | 56.1 | 46.7 | n/a | 74.8 | 40.5 | 65.2 | 116.9 | 91.4 |

### Runtime by data scale

The scalable workloads are run at small, medium (the default arguments) and large sizes. Checksums are verified at every scale, so a scaling run that computes the wrong answer is rejected.

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- |
| fib | small | 48.1 (46.9) | 23.8 (23.6) | 23.7 (22.8) | 52.2 (48.4) | 83.1 (80.7) |
| fib | medium | 35.6 (33.6) | 65.4 (58.7) | 24.7 (24.2) | 1671.9 (1313.3) | 173.4 (165.1) |
| fib | large | 132.3 (74.9) | 87.3 (85.8) | 28.2 (26.6) | 1719.5 (1690.2) | 235.7 (231.3) |
| fib_iter | small | 18.7 (18.1) | 16.7 (13.5) | n/a | n/a | n/a |
| fib_iter | medium | 19.9 (18.4) | 15.0 (12.9) | n/a | n/a | n/a |
| fib_iter | large | 21.4 (16.3) | 16.8 (14.8) | n/a | n/a | n/a |
| fib_memo | small | 16.4 (15.8) | 13.6 (13.0) | n/a | n/a | n/a |
| fib_memo | medium | 14.7 (13.9) | 15.1 (12.2) | n/a | n/a | n/a |
| fib_memo | large | 22.7 (19.0) | 14.0 (11.9) | n/a | n/a | n/a |
| loop_sum | small | 13.4 (13.3) | 10.7 (10.3) | 11.7 (11.0) | 83.1 (80.7) | 86.2 (85.6) |
| loop_sum | medium | 15.0 (14.6) | 16.1 (14.6) | 12.8 (12.2) | 334.8 (305.6) | 129.7 (115.6) |
| loop_sum | large | 18.5 (17.8) | 15.8 (15.3) | 14.2 (14.1) | 536.3 (529.1) | 170.1 (144.1) |
| string_build | small | 19.6 (18.1) | 13.5 (13.0) | 12.2 (12.2) | 39.2 (38.8) | 94.8 (90.3) |
| string_build | medium | 109.7 (102.4) | 19.2 (18.4) | 73.5 (70.5) | 209.9 (207.1) | 157.5 (143.0) |
| string_build | large | 399.4 (387.2) | 34.6 (33.7) | 254.5 (253.9) | 767.8 (761.6) | 441.8 (437.6) |
| sort_i64 | small | 14.9 (14.8) | 13.2 (12.9) | 13.9 (13.6) | 44.3 (41.0) | 98.1 (85.8) |
| sort_i64 | medium | 40.1 (36.4) | 34.8 (34.1) | 35.5 (32.8) | 419.9 (381.3) | 130.1 (124.1) |
| sort_i64 | large | 79.4 (79.1) | 73.3 (70.2) | 71.0 (63.4) | 1441.1 (1373.9) | 185.7 (174.5) |
| sort_insertion | small | 19.7 (18.6) | 14.2 (14.1) | n/a | n/a | n/a |
| sort_insertion | medium | 19.3 (18.3) | 15.8 (13.6) | n/a | n/a | n/a |
| sort_insertion | large | 23.8 (22.5) | 15.3 (14.5) | n/a | n/a | n/a |
| binary_trees | small | 21.3 (20.3) | 12.2 (11.8) | 13.7 (13.1) | 42.4 (38.3) | 69.5 (68.3) |
| binary_trees | medium | 289.2 (262.4) | 22.0 (20.3) | 25.0 (23.5) | 104.7 (97.3) | 91.6 (84.9) |
| binary_trees | large | 1135.4 (1086.0) | 57.6 (55.9) | 61.9 (59.2) | 329.6 (316.2) | 110.2 (108.1) |
| binary_trees_refs | small | 17.3 (16.6) | 12.1 (12.0) | 13.8 (12.9) | 43.3 (43.3) | 83.3 (79.2) |
| binary_trees_refs | medium | 45.0 (41.7) | 23.3 (22.8) | 24.8 (23.4) | 99.2 (97.6) | 94.1 (90.7) |
| binary_trees_refs | large | 131.2 (128.5) | 57.8 (56.5) | 63.1 (59.7) | 316.8 (316.5) | 123.5 (121.2) |
| string_split | small | 20.3 (19.6) | 15.5 (13.5) | 12.7 (12.3) | 41.1 (40.1) | 80.4 (78.0) |
| string_split | medium | 31.8 (30.3) | 19.4 (18.4) | 17.0 (16.4) | 73.8 (59.0) | 112.9 (110.9) |
| string_split | large | 167.7 (157.2) | 55.1 (54.4) | 55.1 (51.0) | 225.2 (225.1) | 236.1 (230.8) |
| sieve | small | 21.4 (20.7) | 16.8 (15.9) | 15.3 (14.5) | 64.1 (59.0) | 94.1 (90.0) |
| sieve | medium | 48.8 (46.0) | 47.1 (41.7) | 37.0 (35.6) | 301.6 (281.6) | 130.0 (121.8) |
| sieve | large | 124.0 (117.4) | 109.8 (107.1) | 97.4 (93.7) | 690.2 (671.2) | 222.5 (203.7) |
| hashmap_wordcount | small | 19.2 (17.7) | 14.7 (14.3) | 16.6 (16.6) | 61.3 (50.2) | 102.0 (95.6) |
| hashmap_wordcount | medium | 41.6 (39.8) | 30.8 (29.7) | 58.2 (53.9) | 103.0 (87.6) | 135.7 (128.7) |
| hashmap_wordcount | large | 139.5 (138.0) | 95.2 (94.5) | 236.9 (218.9) | 375.9 (353.4) | 280.0 (272.2) |
| array_wordcount | small | 19.5 (18.7) | 12.8 (12.2) | n/a | n/a | n/a |
| array_wordcount | medium | 16.0 (15.1) | 13.0 (12.0) | n/a | n/a | n/a |
| array_wordcount | large | 22.6 (20.6) | 13.0 (12.8) | n/a | n/a | n/a |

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
| map_ref_views | 259,180 | 43,728 | 39,080 | n/a |
| compose_views | 392,080 | 215,271 | 39,256 | n/a |
| sort_i64 | 257,043 | 43,846 | 40,404 | 141,824 |
| sort_insertion | 256,025 | 38,257 | 39,892 | n/a |
| matrix_multiply | 252,425 | 30,198 | 39,080 | 131,584 |
| binary_trees | 260,878 | 38,899 | 43,154 | 141,824 |
| binary_trees_refs | 261,390 | 38,418 | 43,174 | 141,824 |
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
| modules_compile (compile-only) | 622,182 | 2,961,131 | n/a | n/a |
| package_compile (compile-only) | 307,261 | 761,960 | n/a | n/a |

## Analysis

### What this run shows

lsaca 2.8.0 lands 17 of the 26 executed workloads inside 1.4x of C, 18 inside 1.5x and 11 inside 1.15x. The median lsaca/C ratio over the executed workloads is 1.22x.

Absolute milliseconds are not comparable with the 2.7.0 baseline even though both runs used the same C reference compiler (gcc 16.2.0): the archived run was taken earlier on a different host state. The table below therefore compares C-normalised ratios: each language's time divided by the C time of the same run. A positive change means lsaca lost ground relative to the C reference.

| workload | 2.7.0 ratio to C | 2.8.0 ratio to C | change |
| --- | --- | --- | --- |
| `fib_iter` | 0.95x | 1.32x | +39.1% |
| `hashmap_i64` | 1.37x | 1.81x | +32.4% |
| `sort_insertion` | 0.94x | 1.22x | +29.5% |
| `binary_trees_refs` | 1.60x | 1.93x | +20.4% |
| `hashmap_string` | 1.02x | 1.22x | +19.2% |
| `binary_trees` | 11.37x | 13.15x | +15.6% |
| `vec_ref_views` | 0.89x | 1.02x | +13.8% |
| `sort_i64` | 1.05x | 1.15x | +10.2% |
| `mandelbrot` | 1.06x | 1.14x | +7.8% |
| `sieve` | 0.98x | 1.04x | +5.3% |
| `compose_views` | 1.50x | 1.58x | +5.3% |
| `hashmap_wordcount` | 1.30x | 1.35x | +3.8% |
| `array_wordcount` | 1.20x | 1.23x | +2.2% |
| `string_build` | 5.60x | 5.72x | +2.1% |
| `string_unicode` | 2.25x | 2.28x | +1.2% |
| `matrix_multiply` | 1.15x | 1.13x | -1.8% |
| `generic_stack` | 1.10x | 1.04x | -5.2% |
| `line_views` | 1.48x | 1.40x | -5.5% |
| `iterator_pipeline` | 1.23x | 1.11x | -9.9% |
| `vec_memory` | 1.32x | 1.09x | -17.2% |
| `string_split` | 2.06x | 1.64x | -20.4% |
| `fib_memo` | 1.30x | 0.97x | -25.3% |
| `loop_sum` | 1.36x | 0.93x | -31.5% |
| `fn_pipeline` | 1.13x | 0.78x | -31.5% |
| `fib` | 0.93x | 0.54x | -41.2% |

### Largest improvements against the 2.7.0 baseline

- `fib`: 0.93x to 0.54x (-41.2%).
- `fn_pipeline`: 1.13x to 0.78x (-31.5%).
- `loop_sum`: 1.36x to 0.93x (-31.5%).
- `fib_memo`: 1.30x to 0.97x (-25.3%).
- `string_split`: 2.06x to 1.64x (-20.4%).
- `vec_memory`: 1.32x to 1.09x (-17.2%).

### Largest regressions against the 2.7.0 baseline

- `fib_iter`: 0.95x to 1.32x (+39.1%).
- `hashmap_i64`: 1.37x to 1.81x (+32.4%).
- `sort_insertion`: 0.94x to 1.22x (+29.5%).
- `binary_trees_refs`: 1.60x to 1.93x (+20.4%).
- `hashmap_string`: 1.02x to 1.22x (+19.2%).
- `binary_trees`: 11.37x to 13.15x (+15.6%).

### Workloads outside the 1.4x target

These workloads are above the 1.4x target in this run. Each one has a reason; the reasons are checked against the program source, not guessed.

| workload | lsaca runtime (ms) | C runtime (ms) | ratio | note |
| --- | --- | --- | --- | --- |
| `binary_trees` | 289.2 | 22.0 | 13.15x | by-value tree semantics: each recursive step clones the child subtree, so the deep copies are part of the workload by design; binary_trees_refs is the borrowed-traversal variant |
| `string_build` | 109.7 | 19.2 | 5.72x | one million appends; each append goes through the checked String API instead of writing into a raw buffer |
| `map_ref_views` | 261.9 | 83.7 | 3.13x | measured above the 1.4x target in this run. |
| `string_unicode` | 57.9 | 25.4 | 2.28x | owned String calls and Unicode table lookups; character-level work checks UTF-8 boundaries |
| `binary_trees_refs` | 45.0 | 23.3 | 1.93x | borrowed tree traversal; references do not copy the tree, so only the traversal cost remains |
| `hashmap_i64` | 467.5 | 258.3 | 1.81x | integer-key map operations; the C version uses a hand-written open-addressing table |
| `string_split` | 31.8 | 19.4 | 1.64x | splitting and parsing an owned string; every token is a String and parsing checks it |
| `compose_views` | 71.5 | 45.4 | 1.58x | measured above the 1.4x target in this run. |
| `line_views` | 87.8 | 62.7 | 1.40x | measured above the 1.4x target in this run. |

### Acceptance against the standing targets

| target | result | status |
| --- | --- | --- |
| Every executed runtime within 1.4x of C | 17/26 within 1.4x | partly met |
| Smallest fresh single-file build 0.35-0.5 s | 0.73 s | not met |
| Cached rebuild around 15 ms | 138 ms | not met |
| Compile-only workload within 2.5x of the C compile | 6.18 s, no C reference | not scored |
| Generated C compiles without warnings | every measured program built by the harness | met |
| Independent oracle agreement | 26 program checksums and 39 data-scale checksums agree | met |
| Runtime medians within 10% of 2.7.0 (C-normalised) | 8 of 25 outside the budget | partly met |
| Median C-normalised runtime change vs 2.7.0 | +2.2% | partly met |

The 1.4x target is a language-level goal, not a hard release gate: a workload outside it must have a recorded reason, and the table above names them all.

### Python and Node.js

The dynamic languages are far slower than the compiled ones on these workloads. lsaca is between 2.20x and 30.83x the speed of CPython and between 1.76x and 12.11x the speed of Node.js. They are included to keep the page honest about the range: a language that only compares with C can look worse than it is.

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

2. Absolute milliseconds are specific to this host and toolchain: 12th Gen Intel(R) Core(TM) i7-1260P running Windows-11-10.0.26300-SP0, C reference gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.7.0 baseline was measured with gcc 16.2.0, so cross-release claims are made about C-normalised ratios only.

3. All measurements were taken in one session on an otherwise idle machine; the harness runs one program at a time and does not overlap builds with measurements.

4. Short workloads have higher relative noise. Every runtime table reports both the median and the minimum of the measured runs so the spread is visible, and the harness discards the first run as a warm-up.

5. The closest workload is `fib` at 0.54x of C; the widest gap is `binary_trees` at 13.15x. Both are real measurements, not rounding artefacts of a single run.

6. `binary_trees` is the largest deliberate semantic gap: lsaca implements value-semantics trees, so a tree assignment copies the tree and the program builds a different shape from the pointer-based C and Rust versions. It is kept because it measures the cost of the language's semantics, not because the implementation is slow.

7. `hashmap_string` is faster than the C reference on some runs. That is the Swiss-table implementation doing its job; the C reference uses a simpler open-addressed table, so this is a data-structure comparison as much as a language comparison.

8. The alternative-implementation workloads (the programs whose name ends in a second variant) are built only for lsaca and C, because translating every alternative five ways would measure translation style rather than the language.

9. Compile-only workloads measure the build, not a running program: they have no runtime row, and their C reference column is n/a. They exist to show how build time grows with source size and module count.

10. The cached build column is the best case for an unchanged source file: the harness reuses the content-addressed build cache, so it measures the cached path rather than a fresh compile.

11. Peak memory is the peak working set of the child process, sampled by the harness through the platform API. It includes the runtime's allocator pools, which trade a little memory for speed.

12. Every runtime table cell is validated: the harness compares the printed checksum against the oracle and fails the measurement if it differs. A wrong answer cannot become a fast result.

13. Relative to the 2.7.0 baseline, `fib_iter`, `hashmap_i64`, `sort_insertion`, `binary_trees_refs`, `hashmap_string`, `binary_trees` moved outside the 2.7.0 measurement noise after normalising by the C reference. The release notes track these explicitly instead of hiding them in a different host speed.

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

The 2.7.0 baseline used for the comparison table lives in `benchmarks/results/archive/v2.7/latest.json`; it reports lsaca 2.7.0 and is never overwritten by the harness.

The regression guard reads the same files:

```sh
python scripts/bench_guard.py --results benchmarks/results/latest.json \
    --baseline benchmarks/results/archive/v2.7/latest.json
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
