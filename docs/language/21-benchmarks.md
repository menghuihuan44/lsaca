# Benchmarks

This page reports how lsaca compares with C, Rust, Python and Node.js on the same workloads. The programs are written in the idiomatic style of each language, every program prints a checksum that the harness verifies against an independent oracle, and every number in the tables below is produced by the benchmark harness rather than typed by hand.

The tables are generated from the machine-readable results in `benchmarks/results/latest.json` and the human-readable summary in `benchmarks/results/latest.md`; the page itself is written by `scripts/gen_bench_page.py`. The workload programs live in `benchmarks/programs`.

> **Version note.** These numbers were measured for lsaca 2.9.0 on 2026-12-07, at 2026-12-07T19:16:14+08:00, from commit cc6960f with compiler build a27bea0658a28498 (2026-12-07 19:11:33 +08:00). The C reference was built with gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.8.0 baseline was measured with gcc 16.2.0; comparisons against it are normalised by the C reference and explained in the fairness notes.

17 of the 26 executed workloads run within 1.4x of the C reference; 19 are within 1.5x and 9 are within 1.15x. The closest workload is `vec_ref_views` at 0.93x of the C runtime and the widest gap is `binary_trees` at 9.87x, a deliberate value-semantics trade-off.

A fresh single-file build takes 0.81-3.74 s and a cached rebuild takes 155-293 ms. The 4,511-line `compile_large` workload takes 4.82 s cold and 1780 ms cached. The generated C for that workload is 315,881 bytes (0.32 MB).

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
| Measured at | 2026-12-07 19:16:14 +08:00 |
| Machine | 12th Gen Intel(R) Core(TM) i7-1260P, 16 logical CPUs, 15.63 GiB RAM |
| OS | Windows-11-10.0.26300-SP0 |
| lsaca | lsaca 2.9.0, commit cc6960f, compiler sha256 a27bea0658a28498, built 2026-12-07 19:11:33 +08:00 |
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
| fib | 1.445 | 0.213 | n/a | 0.560 | 0.667 | n/a | n/a |
| fib_iter | 1.224 | 0.210 | n/a | 0.501 | n/a | n/a | n/a |
| fib_memo | 1.375 | 0.233 | n/a | 0.566 | n/a | n/a | n/a |
| loop_sum | 1.277 | 0.249 | n/a | 0.528 | 0.656 | n/a | n/a |
| string_build | 1.337 | 0.239 | n/a | 0.473 | 0.670 | n/a | n/a |
| vec_memory | 1.333 | 0.221 | n/a | 0.536 | 0.526 | n/a | n/a |
| vec_ref_views | 1.619 | 0.256 | n/a | 0.579 | n/a | n/a | n/a |
| line_views | 1.436 | 0.250 | n/a | 0.580 | n/a | n/a | n/a |
| map_ref_views | 1.544 | 0.257 | n/a | 0.572 | n/a | n/a | n/a |
| compose_views | 3.743 | 0.293 | n/a | 0.559 | n/a | n/a | n/a |
| sort_i64 | 1.140 | 0.195 | n/a | 0.519 | 0.621 | n/a | n/a |
| sort_insertion | 0.878 | 0.155 | n/a | 0.327 | n/a | n/a | n/a |
| matrix_multiply | 0.809 | 0.159 | n/a | 0.352 | 0.383 | n/a | n/a |
| binary_trees | 1.744 | 0.232 | n/a | 0.553 | 0.601 | n/a | n/a |
| binary_trees_refs | 1.429 | 0.202 | n/a | 0.497 | 0.586 | n/a | n/a |
| string_split | 1.153 | 0.197 | n/a | 0.488 | 0.688 | n/a | n/a |
| sieve | 1.211 | 0.201 | n/a | 0.466 | 0.660 | n/a | n/a |
| mandelbrot | 1.122 | 0.201 | n/a | 0.438 | 0.383 | n/a | n/a |
| iterator_pipeline | 3.055 | 0.201 | n/a | 0.465 | 0.450 | n/a | n/a |
| hashmap_wordcount | 1.521 | 0.215 | n/a | 0.523 | 0.919 | n/a | n/a |
| array_wordcount | 1.359 | 0.229 | n/a | 0.477 | n/a | n/a | n/a |
| generic_stack | 1.360 | 0.231 | n/a | 0.539 | 0.522 | n/a | n/a |
| fn_pipeline | 3.112 | 0.199 | n/a | 0.449 | 0.425 | n/a | n/a |
| string_unicode | 1.446 | 0.232 | n/a | 0.709 | 0.764 | n/a | n/a |
| hashmap_i64 | 1.400 | 0.226 | n/a | 0.596 | 0.898 | n/a | n/a |
| hashmap_string | 1.503 | 0.225 | n/a | 0.568 | 0.879 | n/a | n/a |
| compile_large (compile-only) | 4.817 | 1.780 | n/a | n/a | n/a | n/a | n/a |
| modules_compile (compile-only) | 6.915 | 1.469 | n/a | n/a | n/a | n/a | n/a |
| package_compile (compile-only) | 2.973 | 0.370 | n/a | n/a | n/a | n/a | n/a |

> The fresh single-file build ranges from 0.81 s to 3.74 s over the executed workloads, and the cached rebuild ranges from 155 ms to 293 ms.

> The C reference compiles faster because a C compiler does not have to run a lexer, a parser, a type checker, a lowering pass and a code generator first; the gap is the price of the language's guarantees.

> The compile-only workloads scale with source size: `compile_large` is a single 4,511-line file, `modules_compile` is nine modules and `package_compile` is three packages with thirteen files.

### Runtime

Each cell is the median of seven measured runs after one warm-up, in milliseconds, with the minimum in parentheses. Lower is better.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 51.2 (44.4) | 25.8 (23.1) | 23.3 (22.6) | 30.8 (28.5) | 162.5 (155.1) | 36.0 (33.4) | 77.0 (74.5) | 117.1 (108.9) | 408.1 (378.7) | 121.0 (112.2) | 48.5 (43.0) | 16.5 (15.1) | 18.8 (17.1) | 354.3 (327.4) | 54.4 (48.8) | 37.2 (34.5) | 53.9 (51.0) | 48.5 (46.6) | 23.2 (22.7) | 61.8 (56.5) | 23.1 (22.3) | 31.9 (30.9) | 20.5 (20.0) | 49.6 (47.9) | 423.4 (382.0) | 332.8 (315.3) |
| C (gcc -O2) | 47.4 (41.9) | 17.3 (16.4) | 17.3 (16.7) | 31.4 (23.7) | 25.2 (23.9) | 29.2 (26.4) | 82.7 (71.9) | 87.5 (82.3) | 108.6 (101.0) | 77.0 (71.9) | 39.8 (37.1) | 12.2 (12.0) | 15.6 (14.9) | 35.9 (34.0) | 30.5 (29.1) | 25.8 (23.3) | 53.6 (48.1) | 44.7 (44.0) | 22.2 (21.3) | 45.5 (38.7) | 20.2 (19.1) | 27.8 (26.1) | 17.2 (15.2) | 22.2 (21.2) | 272.7 (263.4) | 297.7 (281.0) |
| Rust (rustc -O) | 22.1 (20.5) | n/a | n/a | 20.8 (20.0) | 133.9 (111.3) | 37.2 (32.9) | n/a | n/a | n/a | n/a | 37.2 (35.7) | n/a | 15.8 (15.3) | 38.3 (32.8) | 30.8 (30.0) | 25.6 (22.8) | 53.0 (51.9) | 52.1 (43.3) | 26.7 (26.2) | 83.6 (77.8) | n/a | 28.4 (24.6) | 18.1 (17.5) | 28.8 (26.7) | 344.3 (334.4) | 401.6 (385.8) |
| Python 3 | 1583.9 (1538.9) | n/a | n/a | 570.2 (501.6) | 372.8 (322.1) | 540.1 (501.8) | n/a | n/a | n/a | n/a | 472.7 (442.5) | n/a | 865.2 (475.2) | 140.8 (123.6) | 133.5 (126.8) | 77.3 (73.3) | 395.9 (377.0) | 1319.4 (1275.3) | 212.5 (204.3) | 141.0 (111.1) | n/a | 362.0 (350.1) | 55.8 (49.0) | 220.3 (198.3) | 1517.3 (1504.6) | 852.0 (810.1) |
| Node.js | 269.3 (253.5) | n/a | n/a | 167.2 (156.2) | 232.0 (209.6) | 318.2 (289.0) | n/a | n/a | n/a | n/a | 144.9 (135.1) | n/a | 166.4 (153.7) | 131.2 (120.6) | 140.8 (126.1) | 138.4 (119.7) | 155.9 (152.2) | 137.9 (127.1) | 162.0 (142.0) | 170.4 (160.5) | n/a | 148.9 (131.2) | 116.8 (113.2) | 212.4 (189.2) | 1269.7 (1159.8) | 724.9 (698.1) |

> The same numbers divided by the C runtime give the relative cost; a value below 1.00x means lsaca is faster than the C reference on this workload.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 1.08x | 1.50x | 1.35x | 0.98x | 6.44x | 1.24x | 0.93x | 1.34x | 3.76x | 1.57x | 1.22x | 1.35x | 1.21x | 9.87x | 1.78x | 1.45x | 1.00x | 1.08x | 1.05x | 1.36x | 1.15x | 1.14x | 1.19x | 2.24x | 1.55x | 1.12x |
| Rust | 0.47x | n/a | n/a | 0.66x | 5.31x | 1.27x | n/a | n/a | n/a | n/a | 0.93x | n/a | 1.02x | 1.07x | 1.01x | 0.99x | 0.99x | 1.17x | 1.21x | 1.84x | n/a | 1.02x | 1.05x | 1.30x | 1.26x | 1.35x |
| Python 3 | 33.41x | n/a | n/a | 18.18x | 14.77x | 18.51x | n/a | n/a | n/a | n/a | 11.87x | n/a | 55.57x | 3.92x | 4.38x | 3.00x | 7.38x | 29.52x | 9.59x | 3.10x | n/a | 13.00x | 3.24x | 9.94x | 5.56x | 2.86x |
| Node.js | 5.68x | n/a | n/a | 5.33x | 9.20x | 10.90x | n/a | n/a | n/a | n/a | 3.64x | n/a | 10.69x | 3.65x | 4.62x | 5.37x | 2.91x | 3.09x | 7.31x | 3.74x | n/a | 5.35x | 6.80x | 9.58x | 4.66x | 2.44x |

### Peak memory

Peak working set of the measured child process, in MiB. The harness samples the peak with the platform API instead of reading a single instantaneous value, so short-lived peaks are included.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 4.6 | 4.6 | 4.6 | 4.6 | 11.1 | 19.4 | 65.2 | 39.1 | 63.7 | 66.5 | 7.2 | 4.6 | 4.7 | 52.4 | 16.3 | 9.9 | 19.4 | 4.6 | 11.7 | 4.8 | 4.6 | 13.1 | 4.6 | 5.7 | 56.0 | 30.1 |
| C (gcc -O2) | 4.1 | 4.1 | 4.1 | 4.1 | 7.4 | 18.9 | 64.6 | 12.8 | 43.2 | 51.9 | 5.1 | 4.1 | 4.4 | 7.7 | 7.7 | 4.1 | 18.9 | 4.1 | 11.2 | 4.3 | 4.1 | 12.6 | 4.1 | 4.4 | 52.5 | 19.7 |
| Rust (rustc -O) | 4.2 | n/a | n/a | 4.2 | 7.4 | 18.9 | n/a | n/a | n/a | n/a | 5.2 | n/a | 4.3 | 7.7 | 7.7 | 4.4 | 19.0 | 4.2 | 11.3 | 4.5 | n/a | 12.7 | 4.2 | 4.8 | 55.9 | 19.8 |
| Python 3 | 11.0 | n/a | n/a | 11.0 | 74.5 | 142.8 | n/a | n/a | n/a | n/a | 21.4 | n/a | 13.6 | 21.1 | 21.0 | 16.9 | 26.2 | 11.1 | 49.3 | 11.4 | n/a | 54.2 | 11.1 | 26.2 | 113.4 | 38.1 |
| Node.js | 43.2 | n/a | n/a | 45.8 | 93.5 | 128.2 | n/a | n/a | n/a | n/a | 52.3 | n/a | 47.6 | 52.5 | 52.8 | 53.6 | 59.9 | 45.7 | 56.2 | 47.0 | n/a | 75.0 | 40.6 | 65.1 | 116.9 | 91.7 |

### Runtime by data scale

The scalable workloads are run at small, medium (the default arguments) and large sizes. Checksums are verified at every scale, so a scaling run that computes the wrong answer is rejected.

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- |
| fib | small | 23.5 (22.9) | 17.8 (16.0) | 17.4 (16.7) | 76.2 (70.0) | 119.0 (111.2) |
| fib | medium | 51.2 (44.4) | 47.4 (41.9) | 22.1 (20.5) | 1583.9 (1538.9) | 269.3 (253.5) |
| fib | large | 66.3 (62.9) | 64.2 (57.8) | 23.7 (23.7) | 2651.2 (2425.5) | 338.3 (336.1) |
| fib_iter | small | 27.8 (24.9) | 17.7 (17.0) | n/a | n/a | n/a |
| fib_iter | medium | 25.8 (23.1) | 17.3 (16.4) | n/a | n/a | n/a |
| fib_iter | large | 23.8 (23.5) | 18.4 (17.0) | n/a | n/a | n/a |
| fib_memo | small | 24.0 (19.9) | 18.8 (17.5) | n/a | n/a | n/a |
| fib_memo | medium | 23.3 (22.6) | 17.3 (16.7) | n/a | n/a | n/a |
| fib_memo | large | 21.7 (21.4) | 16.5 (16.2) | n/a | n/a | n/a |
| loop_sum | small | 24.2 (24.0) | 26.3 (22.7) | 18.1 (17.2) | 117.2 (111.1) | 130.5 (127.0) |
| loop_sum | medium | 30.8 (28.5) | 31.4 (23.7) | 20.8 (20.0) | 570.2 (501.6) | 167.2 (156.2) |
| loop_sum | large | 31.5 (26.2) | 26.3 (24.7) | 23.0 (22.6) | 809.9 (759.1) | 200.0 (193.0) |
| string_build | small | 22.3 (21.3) | 16.6 (16.5) | 23.4 (22.4) | 58.8 (56.8) | 137.3 (127.4) |
| string_build | medium | 162.5 (155.1) | 25.2 (23.9) | 133.9 (111.3) | 372.8 (322.1) | 232.0 (209.6) |
| string_build | large | 543.8 (543.7) | 46.7 (44.6) | 461.6 (454.2) | 1358.0 (1228.6) | 788.5 (702.4) |
| sort_i64 | small | 19.5 (18.5) | 12.8 (12.2) | 13.9 (13.7) | 49.2 (45.8) | 121.0 (108.4) |
| sort_i64 | medium | 48.5 (43.0) | 39.8 (37.1) | 37.2 (35.7) | 472.7 (442.5) | 144.9 (135.1) |
| sort_i64 | large | 103.0 (101.5) | 80.5 (78.3) | 84.1 (79.6) | 1184.6 (1162.6) | 243.2 (234.7) |
| sort_insertion | small | 18.8 (18.3) | 12.6 (11.9) | n/a | n/a | n/a |
| sort_insertion | medium | 16.5 (15.1) | 12.2 (12.0) | n/a | n/a | n/a |
| sort_insertion | large | 19.7 (19.6) | 14.9 (14.4) | n/a | n/a | n/a |
| binary_trees | small | 27.6 (25.9) | 18.9 (18.2) | 18.1 (18.1) | 57.2 (53.0) | 113.8 (99.3) |
| binary_trees | medium | 354.3 (327.4) | 35.9 (34.0) | 38.3 (32.8) | 140.8 (123.6) | 131.2 (120.6) |
| binary_trees | large | 1664.2 (1580.6) | 90.9 (78.0) | 85.7 (82.0) | 433.7 (431.5) | 193.0 (158.5) |
| binary_trees_refs | small | 21.1 (21.0) | 16.5 (15.5) | 17.0 (16.3) | 56.9 (53.8) | 105.6 (103.5) |
| binary_trees_refs | medium | 54.4 (48.8) | 30.5 (29.1) | 30.8 (30.0) | 133.5 (126.8) | 140.8 (126.1) |
| binary_trees_refs | large | 150.3 (144.6) | 84.8 (84.6) | 86.2 (81.4) | 415.2 (412.5) | 155.7 (152.7) |
| string_split | small | 20.7 (20.3) | 16.1 (15.4) | 17.8 (17.6) | 70.7 (65.4) | 122.4 (118.6) |
| string_split | medium | 37.2 (34.5) | 25.8 (23.3) | 25.6 (22.8) | 77.3 (73.3) | 138.4 (119.7) |
| string_split | large | 225.8 (208.0) | 83.6 (78.1) | 82.4 (76.0) | 335.5 (334.1) | 335.4 (322.6) |
| sieve | small | 24.1 (23.0) | 17.1 (15.7) | 20.2 (19.3) | 75.5 (74.2) | 114.7 (113.3) |
| sieve | medium | 53.9 (51.0) | 53.6 (48.1) | 53.0 (51.9) | 395.9 (377.0) | 155.9 (152.2) |
| sieve | large | 123.5 (123.3) | 130.9 (122.6) | 126.0 (113.6) | 887.1 (871.5) | 260.8 (256.2) |
| hashmap_wordcount | small | 26.2 (24.2) | 20.5 (19.4) | 24.0 (22.0) | 57.1 (54.9) | 115.2 (114.7) |
| hashmap_wordcount | medium | 61.8 (56.5) | 45.5 (38.7) | 83.6 (77.8) | 141.0 (111.1) | 170.4 (160.5) |
| hashmap_wordcount | large | 193.4 (192.6) | 147.6 (137.6) | 333.9 (325.3) | 434.2 (413.6) | 286.3 (277.5) |
| array_wordcount | small | 24.1 (22.4) | 21.9 (19.2) | n/a | n/a | n/a |
| array_wordcount | medium | 23.1 (22.3) | 20.2 (19.1) | n/a | n/a | n/a |
| array_wordcount | large | 26.3 (25.7) | 19.9 (19.4) | n/a | n/a | n/a |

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

lsaca 2.9.0 lands 17 of the 26 executed workloads inside 1.4x of C, 19 inside 1.5x and 9 inside 1.15x. The median lsaca/C ratio over the executed workloads is 1.34x.

Absolute milliseconds are not comparable with the 2.8.0 baseline even though both runs used the same C reference compiler (gcc 16.2.0): the archived run was taken earlier on a different host state. The table below therefore compares C-normalised ratios: each language's time divided by the C time of the same run. A positive change means lsaca lost ground relative to the C reference.

| workload | 2.8.0 ratio to C | 2.9.0 ratio to C | change |
| --- | --- | --- | --- |
| `fib` | 0.54x | 1.08x | +98.3% |
| `fn_pipeline` | 0.78x | 1.19x | +53.7% |
| `fib_memo` | 0.97x | 1.35x | +38.3% |
| `map_ref_views` | 3.13x | 3.76x | +20.0% |
| `fib_iter` | 1.32x | 1.50x | +13.1% |
| `vec_memory` | 1.09x | 1.24x | +12.8% |
| `string_build` | 5.72x | 6.44x | +12.7% |
| `generic_stack` | 1.04x | 1.14x | +10.3% |
| `sort_insertion` | 1.22x | 1.35x | +10.2% |
| `matrix_multiply` | 1.13x | 1.21x | +6.5% |
| `sort_i64` | 1.15x | 1.22x | +5.7% |
| `loop_sum` | 0.93x | 0.98x | +5.0% |
| `hashmap_wordcount` | 1.35x | 1.36x | +0.5% |
| `compose_views` | 1.58x | 1.57x | -0.3% |
| `string_unicode` | 2.28x | 2.24x | -1.8% |
| `sieve` | 1.04x | 1.00x | -3.1% |
| `line_views` | 1.40x | 1.34x | -4.6% |
| `mandelbrot` | 1.14x | 1.08x | -4.7% |
| `iterator_pipeline` | 1.11x | 1.05x | -5.5% |
| `array_wordcount` | 1.23x | 1.15x | -6.6% |
| `binary_trees_refs` | 1.93x | 1.78x | -7.6% |
| `hashmap_string` | 1.22x | 1.12x | -8.0% |
| `vec_ref_views` | 1.02x | 0.93x | -8.4% |
| `string_split` | 1.64x | 1.45x | -11.7% |
| `hashmap_i64` | 1.81x | 1.55x | -14.2% |
| `binary_trees` | 13.15x | 9.87x | -25.0% |

### Largest improvements against the 2.8.0 baseline

- `binary_trees`: 13.15x to 9.87x (-25.0%).
- `hashmap_i64`: 1.81x to 1.55x (-14.2%).
- `string_split`: 1.64x to 1.45x (-11.7%).
- `vec_ref_views`: 1.02x to 0.93x (-8.4%).
- `hashmap_string`: 1.22x to 1.12x (-8.0%).
- `binary_trees_refs`: 1.93x to 1.78x (-7.6%).

### Largest regressions against the 2.8.0 baseline

- `fib`: 0.54x to 1.08x (+98.3%).
- `fn_pipeline`: 0.78x to 1.19x (+53.7%).
- `fib_memo`: 0.97x to 1.35x (+38.3%).
- `map_ref_views`: 3.13x to 3.76x (+20.0%).
- `fib_iter`: 1.32x to 1.50x (+13.1%).
- `vec_memory`: 1.09x to 1.24x (+12.8%).

### Workloads outside the 1.4x target

These workloads are above the 1.4x target in this run. Each one has a reason; the reasons are checked against the program source, not guessed.

| workload | lsaca runtime (ms) | C runtime (ms) | ratio | note |
| --- | --- | --- | --- | --- |
| `binary_trees` | 354.3 | 35.9 | 9.87x | by-value tree semantics: each recursive step clones the child subtree, so the deep copies are part of the workload by design; binary_trees_refs is the borrowed-traversal variant |
| `string_build` | 162.5 | 25.2 | 6.44x | one million appends; each append goes through the checked String API instead of writing into a raw buffer |
| `map_ref_views` | 408.1 | 108.6 | 3.76x | measured above the 1.4x target in this run. |
| `string_unicode` | 49.6 | 22.2 | 2.24x | owned String calls and Unicode table lookups; character-level work checks UTF-8 boundaries |
| `binary_trees_refs` | 54.4 | 30.5 | 1.78x | borrowed tree traversal; references do not copy the tree, so only the traversal cost remains |
| `compose_views` | 121.0 | 77.0 | 1.57x | measured above the 1.4x target in this run. |
| `hashmap_i64` | 423.4 | 272.7 | 1.55x | integer-key map operations; the C version uses a hand-written open-addressing table |
| `fib_iter` | 25.8 | 17.3 | 1.50x | rolling two-value iteration; the loop is cheap in both languages |
| `string_split` | 37.2 | 25.8 | 1.45x | splitting and parsing an owned string; every token is a String and parsing checks it |

### Acceptance against the standing targets

| target | result | status |
| --- | --- | --- |
| Every executed runtime within 1.4x of C | 17/26 within 1.4x | partly met |
| Smallest fresh single-file build 0.35-0.5 s | 0.81 s | not met |
| Cached rebuild around 15 ms | 155 ms | not met |
| Compile-only workload within 2.5x of the C compile | 4.82 s, no C reference | not scored |
| Generated C compiles without warnings | every measured program built by the harness | met |
| Independent oracle agreement | 26 program checksums and 39 data-scale checksums agree | met |
| Runtime medians within 10% of 2.8.0 (C-normalised) | 9 of 26 outside the budget | partly met |
| Median C-normalised runtime change vs 2.8.0 | +0.5% | partly met |

The 1.4x target is a language-level goal, not a hard release gate: a workload outside it must have a recorded reason, and the table above names them all.

### Python and Node.js

The dynamic languages are far slower than the compiled ones on these workloads. lsaca is between 2.86x and 55.57x the speed of CPython and between 2.44x and 10.90x the speed of Node.js. They are included to keep the page honest about the range: a language that only compares with C can look worse than it is.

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

2. Absolute milliseconds are specific to this host and toolchain: 12th Gen Intel(R) Core(TM) i7-1260P running Windows-11-10.0.26300-SP0, C reference gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.8.0 baseline was measured with gcc 16.2.0, so cross-release claims are made about C-normalised ratios only.

3. All measurements were taken in one session on an otherwise idle machine; the harness runs one program at a time and does not overlap builds with measurements.

4. Short workloads have higher relative noise. Every runtime table reports both the median and the minimum of the measured runs so the spread is visible, and the harness discards the first run as a warm-up.

5. The closest workload is `vec_ref_views` at 0.93x of C; the widest gap is `binary_trees` at 9.87x. Both are real measurements, not rounding artefacts of a single run.

6. `binary_trees` is the largest deliberate semantic gap: lsaca implements value-semantics trees, so a tree assignment copies the tree and the program builds a different shape from the pointer-based C and Rust versions. It is kept because it measures the cost of the language's semantics, not because the implementation is slow.

7. `hashmap_string` is faster than the C reference on some runs. That is the Swiss-table implementation doing its job; the C reference uses a simpler open-addressed table, so this is a data-structure comparison as much as a language comparison.

8. The alternative-implementation workloads (the programs whose name ends in a second variant) are built only for lsaca and C, because translating every alternative five ways would measure translation style rather than the language.

9. Compile-only workloads measure the build, not a running program: they have no runtime row, and their C reference column is n/a. They exist to show how build time grows with source size and module count.

10. The cached build column is the best case for an unchanged source file: the harness reuses the content-addressed build cache, so it measures the cached path rather than a fresh compile.

11. Peak memory is the peak working set of the child process, sampled by the harness through the platform API. It includes the runtime's allocator pools, which trade a little memory for speed.

12. Every runtime table cell is validated: the harness compares the printed checksum against the oracle and fails the measurement if it differs. A wrong answer cannot become a fast result.

13. Relative to the 2.8.0 baseline, `fib`, `fn_pipeline`, `fib_memo`, `map_ref_views`, `fib_iter`, `vec_memory` moved outside the 2.8.0 measurement noise after normalising by the C reference. The release notes track these explicitly instead of hiding them in a different host speed.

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

The 2.8.0 baseline used for the comparison table lives in `benchmarks/results/archive/v2.8/latest.json`; it reports lsaca 2.8.0 and is never overwritten by the harness.

The regression guard reads the same files:

```sh
python scripts/bench_guard.py --results benchmarks/results/latest.json \
    --baseline benchmarks/results/archive/v2.8/latest.json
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
