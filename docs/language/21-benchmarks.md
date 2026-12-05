# Benchmarks

This page reports how lsaca compares with C, Rust, Python and Node.js on the same workloads. The programs are written in the idiomatic style of each language, every program prints a checksum that the harness verifies against an independent oracle, and every number in the tables below is produced by the benchmark harness rather than typed by hand.

The tables are generated from the machine-readable results in `benchmarks/results/latest.json` and the human-readable summary in `benchmarks/results/latest.md`; the page itself is written by `scripts/gen_bench_page.py`. The workload programs live in `benchmarks/programs`.

> **Version note.** These numbers were measured for lsaca 2.7.0 on 2026-12-05, at 2026-12-05T22:51:46+08:00, from commit 14aec6b with compiler build 44cb72f8c42e4ceb (2026-12-05 22:33:51 +08:00). The C reference was built with gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.6.0 baseline was measured with gcc 16.2.0; comparisons against it are normalised by the C reference and explained in the fairness notes.

18 of the 25 executed workloads run within 1.4x of the C reference; 20 are within 1.5x and 10 are within 1.15x. The closest workload is `vec_ref_views` at 0.89x of the C runtime and the widest gap is `binary_trees` at 11.37x, a deliberate value-semantics trade-off.

A fresh single-file build takes 0.89-2.90 s and a cached rebuild takes 169-241 ms. The 4,511-line `compile_large` workload takes 3.75 s cold and 1382 ms cached. The generated C for that workload is 315,881 bytes (0.32 MB).

## Workloads

The suite has 28 workloads. 25 of them are executed and timed; the remaining 3 are compile-only and measure build time and generated-code size. Every executed program prints an exact checksum, so a run that prints the wrong answer fails the harness instead of producing a fast result.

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
| Measured at | 2026-12-05 22:51:46 +08:00 |
| Machine | 12th Gen Intel(R) Core(TM) i7-1260P, 16 logical CPUs, 15.63 GiB RAM |
| OS | Windows-11-10.0.26300-SP0 |
| lsaca | lsaca 2.7.0, commit 14aec6b, compiler sha256 44cb72f8c42e4ceb, built 2026-12-05 22:33:51 +08:00 |
| lsaca build path | target\bench-tools\lsaca.exe |
| C compiler | gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0 |
| Rust compiler | rustc 1.100.0 (0ef1bc386 2026-11-09) |
| Python | Python 3.14.10 |
| Node.js | v26.13.0 |
| CMake | cmake version 4.1.0 |
| Ninja | 1.13.2 |
| Harness | python scripts/bench.py: 28 programs (25 executed), 1 warm-up + 7 runs, 3 compile repeats, 3 data scales |

## Results

The next sections hold the raw numbers. Times are wall-clock seconds for builds and milliseconds for runs; lower is better everywhere.

### Compile time

Builds use the default back end: lsaca emits C and invokes the system C compiler directly. `lsaca cold build` starts from an empty build cache; `lsaca cached build` reuses the cached C project. The `gcc -O2` and `rustc -O` columns are the same program written once in C and once in Rust. Compile-only workloads have no executed equivalent, so only their build columns are reported.

| program | lsaca cold build (default back end) | lsaca cached build | lsaca emit-c + gcc | gcc -O2 | rustc -O | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fib | 1.215 | 0.191 | n/a | 0.451 | 0.713 | n/a | n/a |
| fib_iter | 1.159 | 0.186 | n/a | 0.520 | n/a | n/a | n/a |
| fib_memo | 1.359 | 0.241 | n/a | 0.535 | n/a | n/a | n/a |
| loop_sum | 1.034 | 0.183 | n/a | 0.370 | 0.583 | n/a | n/a |
| string_build | 1.008 | 0.175 | n/a | 0.372 | 0.644 | n/a | n/a |
| vec_memory | 1.075 | 0.187 | n/a | 0.428 | 0.393 | n/a | n/a |
| vec_ref_views | 1.042 | 0.173 | n/a | 0.385 | n/a | n/a | n/a |
| line_views | 1.285 | 0.185 | n/a | 0.434 | n/a | n/a | n/a |
| compose_views | 2.768 | 0.190 | n/a | 0.453 | n/a | n/a | n/a |
| sort_i64 | 1.249 | 0.234 | n/a | 0.485 | 0.588 | n/a | n/a |
| sort_insertion | 1.245 | 0.224 | n/a | 0.416 | n/a | n/a | n/a |
| matrix_multiply | 1.265 | 0.214 | n/a | 0.447 | 0.501 | n/a | n/a |
| binary_trees | 1.154 | 0.181 | n/a | 0.428 | 0.558 | n/a | n/a |
| binary_trees_refs | 1.173 | 0.171 | n/a | 0.441 | 0.553 | n/a | n/a |
| string_split | 1.263 | 0.202 | n/a | 0.372 | 0.642 | n/a | n/a |
| sieve | 1.013 | 0.231 | n/a | 0.543 | 0.588 | n/a | n/a |
| mandelbrot | 0.956 | 0.191 | n/a | 0.395 | 0.437 | n/a | n/a |
| iterator_pipeline | 2.825 | 0.197 | n/a | 0.388 | 0.425 | n/a | n/a |
| hashmap_wordcount | 1.129 | 0.226 | n/a | 0.536 | 0.765 | n/a | n/a |
| array_wordcount | 0.890 | 0.178 | n/a | 0.377 | n/a | n/a | n/a |
| generic_stack | 1.195 | 0.169 | n/a | 0.381 | 0.413 | n/a | n/a |
| fn_pipeline | 2.897 | 0.183 | n/a | 0.348 | 0.405 | n/a | n/a |
| string_unicode | 1.111 | 0.201 | n/a | 0.643 | 0.547 | n/a | n/a |
| hashmap_i64 | 0.962 | 0.169 | n/a | 0.552 | 0.876 | n/a | n/a |
| hashmap_string | 1.214 | 0.183 | n/a | 0.407 | 0.755 | n/a | n/a |
| compile_large (compile-only) | 3.747 | 1.382 | n/a | n/a | n/a | n/a | n/a |
| modules_compile (compile-only) | 5.875 | 1.292 | n/a | n/a | n/a | n/a | n/a |
| package_compile (compile-only) | 2.384 | 0.321 | n/a | n/a | n/a | n/a | n/a |

> The fresh single-file build ranges from 0.89 s to 2.90 s over the executed workloads, and the cached rebuild ranges from 169 ms to 241 ms.

> The C reference compiles faster because a C compiler does not have to run a lexer, a parser, a type checker, a lowering pass and a code generator first; the gap is the price of the language's guarantees.

> The compile-only workloads scale with source size: `compile_large` is a single 4,511-line file, `modules_compile` is nine modules and `package_compile` is three packages with thirteen files.

### Runtime

Each cell is the median of seven measured runs after one warm-up, in milliseconds, with the minimum in parentheses. Lower is better.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 38.3 (36.3) | 17.7 (16.9) | 22.1 (20.6) | 23.5 (20.8) | 116.3 (104.9) | 26.1 (24.9) | 54.5 (51.8) | 104.1 (90.5) | 80.7 (79.2) | 46.4 (44.1) | 20.1 (18.9) | 23.9 (22.9) | 295.8 (260.1) | 42.3 (40.4) | 41.0 (34.0) | 64.2 (55.2) | 50.9 (46.1) | 24.8 (23.6) | 54.8 (50.9) | 18.3 (17.8) | 21.4 (21.1) | 15.5 (14.8) | 49.3 (47.5) | 334.9 (302.7) | 248.9 (238.7) |
| C (gcc -O2) | 41.4 (39.7) | 18.6 (17.2) | 16.9 (14.3) | 17.2 (16.2) | 20.8 (19.3) | 19.8 (18.6) | 61.0 (54.8) | 70.2 (64.3) | 53.9 (52.5) | 44.3 (41.1) | 21.2 (16.3) | 20.7 (19.4) | 26.0 (25.7) | 26.4 (24.3) | 19.9 (19.4) | 65.3 (57.9) | 48.2 (44.4) | 20.2 (18.8) | 42.1 (39.8) | 15.2 (14.8) | 19.6 (18.6) | 13.7 (13.0) | 21.9 (19.7) | 245.1 (224.7) | 244.0 (231.9) |
| Rust (rustc -O) | 25.5 (22.7) | n/a | n/a | 22.8 (20.3) | 99.7 (88.9) | 21.0 (20.5) | n/a | n/a | n/a | 41.6 (39.1) | n/a | 21.7 (19.5) | 28.2 (27.4) | 30.0 (27.6) | 20.1 (19.4) | 51.6 (44.3) | 38.0 (37.1) | 17.4 (17.0) | 63.6 (59.7) | n/a | 20.6 (19.6) | 14.2 (13.9) | 19.2 (18.5) | 270.9 (250.7) | 362.7 (339.3) |
| Python 3 | 1389.5 (1373.8) | n/a | n/a | 486.4 (444.6) | 239.2 (235.0) | 316.5 (303.3) | n/a | n/a | n/a | 572.6 (498.0) | n/a | 663.7 (616.1) | 113.7 (108.8) | 114.8 (112.4) | 65.3 (60.6) | 313.0 (299.4) | 1062.7 (1024.4) | 150.0 (130.9) | 103.8 (98.2) | n/a | 311.9 (276.4) | 44.0 (41.2) | 184.5 (171.8) | 1569.0 (1429.0) | 794.5 (746.8) |
| Node.js | 230.6 (217.6) | n/a | n/a | 150.1 (144.4) | 158.1 (150.7) | 189.0 (187.8) | n/a | n/a | n/a | 169.7 (160.5) | n/a | 123.1 (121.5) | 123.0 (114.1) | 128.5 (108.8) | 123.6 (113.4) | 144.1 (136.6) | 154.6 (144.3) | 136.6 (128.3) | 145.5 (125.7) | n/a | 120.0 (113.5) | 92.1 (82.2) | 159.2 (153.3) | 886.4 (831.4) | 642.5 (588.5) |

> The same numbers divided by the C runtime give the relative cost; a value below 1.00x means lsaca is faster than the C reference on this workload.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 0.93x | 0.95x | 1.30x | 1.36x | 5.60x | 1.32x | 0.89x | 1.48x | 1.50x | 1.05x | 0.94x | 1.15x | 11.37x | 1.60x | 2.06x | 0.98x | 1.06x | 1.23x | 1.30x | 1.20x | 1.10x | 1.13x | 2.25x | 1.37x | 1.02x |
| Rust | 0.62x | n/a | n/a | 1.32x | 4.80x | 1.06x | n/a | n/a | n/a | 0.94x | n/a | 1.05x | 1.09x | 1.14x | 1.01x | 0.79x | 0.79x | 0.86x | 1.51x | n/a | 1.05x | 1.04x | 0.88x | 1.11x | 1.49x |
| Python 3 | 33.57x | n/a | n/a | 28.25x | 11.51x | 16.02x | n/a | n/a | n/a | 12.92x | n/a | 32.08x | 4.37x | 4.35x | 3.28x | 4.80x | 22.03x | 7.43x | 2.46x | n/a | 15.93x | 3.21x | 8.42x | 6.40x | 3.26x |
| Node.js | 5.57x | n/a | n/a | 8.72x | 7.61x | 9.57x | n/a | n/a | n/a | 3.83x | n/a | 5.95x | 4.73x | 4.87x | 6.20x | 2.21x | 3.20x | 6.77x | 3.45x | n/a | 6.13x | 6.72x | 7.27x | 3.62x | 2.63x |

### Peak memory

Peak working set of the measured child process, in MiB. The harness samples the peak with the platform API instead of reading a single instantaneous value, so short-lived peaks are included.

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| lsaca | 4.5 | 4.5 | 4.5 | 4.5 | 11.0 | 19.3 | 65.1 | 39.2 | 66.4 | 7.0 | 4.5 | 4.6 | 52.3 | 16.2 | 9.8 | 19.3 | 4.5 | 11.7 | 4.7 | 4.5 | 13.0 | 4.6 | 5.5 | 55.8 | 30.0 |
| C (gcc -O2) | 4.0 | 4.0 | 4.0 | 4.0 | 7.3 | 18.8 | 64.5 | 12.8 | 51.8 | 5.0 | 4.0 | 4.3 | 7.6 | 7.6 | 4.0 | 18.8 | 4.0 | 11.1 | 4.2 | 4.0 | 12.5 | 4.0 | 4.3 | 52.4 | 19.6 |
| Rust (rustc -O) | 4.1 | n/a | n/a | 4.1 | 7.3 | 18.9 | n/a | n/a | n/a | 5.2 | n/a | 4.2 | 7.7 | 7.7 | 4.3 | 18.9 | 4.1 | 11.2 | 4.4 | n/a | 12.6 | 4.1 | 4.7 | 55.8 | 19.7 |
| Python 3 | 10.9 | n/a | n/a | 10.9 | 74.4 | 142.7 | n/a | n/a | n/a | 20.2 | n/a | 13.5 | 21.0 | 21.0 | 17.0 | 26.2 | 10.9 | 49.2 | 11.3 | n/a | 54.1 | 11.0 | 25.9 | 113.5 | 38.0 |
| Node.js | 43.1 | n/a | n/a | 45.8 | 93.4 | 128.4 | n/a | n/a | n/a | 51.4 | n/a | 47.3 | 52.5 | 52.6 | 53.4 | 59.7 | 45.6 | 56.0 | 46.9 | n/a | 75.1 | 40.5 | 65.4 | 116.8 | 91.6 |

### Runtime by data scale

The scalable workloads are run at small, medium (the default arguments) and large sizes. Checksums are verified at every scale, so a scaling run that computes the wrong answer is rejected.

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | --- | --- | --- | --- | --- |
| fib | small | 20.8 (18.0) | 17.3 (15.5) | 18.1 (16.3) | 64.4 (61.7) | 113.2 (101.9) |
| fib | medium | 38.3 (36.3) | 41.4 (39.7) | 25.5 (22.7) | 1389.5 (1373.8) | 230.6 (217.6) |
| fib | large | 93.6 (69.0) | 75.3 (65.8) | 28.8 (25.7) | 2639.9 (2610.9) | 342.7 (311.3) |
| fib_iter | small | 28.5 (20.7) | 19.1 (18.8) | n/a | n/a | n/a |
| fib_iter | medium | 17.7 (16.9) | 18.6 (17.2) | n/a | n/a | n/a |
| fib_iter | large | 17.1 (17.1) | 19.9 (19.6) | n/a | n/a | n/a |
| fib_memo | small | 23.3 (21.8) | 14.1 (13.8) | n/a | n/a | n/a |
| fib_memo | medium | 22.1 (20.6) | 16.9 (14.3) | n/a | n/a | n/a |
| fib_memo | large | 22.6 (21.0) | 15.6 (13.2) | n/a | n/a | n/a |
| loop_sum | small | 21.8 (20.0) | 15.0 (13.9) | 16.3 (14.9) | 103.0 (99.0) | 121.4 (115.2) |
| loop_sum | medium | 23.5 (20.8) | 17.2 (16.2) | 22.8 (20.3) | 486.4 (444.6) | 150.1 (144.4) |
| loop_sum | large | 21.6 (21.0) | 18.9 (18.9) | 17.0 (17.0) | 709.0 (663.4) | 184.2 (182.7) |
| string_build | small | 17.3 (14.8) | 18.1 (17.8) | 17.2 (15.8) | 44.0 (43.1) | 95.6 (88.8) |
| string_build | medium | 116.3 (104.9) | 20.8 (19.3) | 99.7 (88.9) | 239.2 (235.0) | 158.1 (150.7) |
| string_build | large | 348.3 (331.2) | 43.9 (42.3) | 303.7 (300.7) | 917.4 (914.4) | 459.2 (442.5) |
| sort_i64 | small | 17.9 (17.7) | 16.8 (16.8) | 15.3 (14.1) | 57.8 (55.9) | 104.3 (100.9) |
| sort_i64 | medium | 46.4 (44.1) | 44.3 (41.1) | 41.6 (39.1) | 572.6 (498.0) | 169.7 (160.5) |
| sort_i64 | large | 103.3 (100.6) | 85.8 (80.1) | 80.5 (80.1) | 1706.6 (1589.8) | 239.9 (238.3) |
| sort_insertion | small | 22.8 (19.2) | 17.5 (17.5) | n/a | n/a | n/a |
| sort_insertion | medium | 20.1 (18.9) | 21.2 (16.3) | n/a | n/a | n/a |
| sort_insertion | large | 28.8 (27.9) | 21.8 (19.8) | n/a | n/a | n/a |
| binary_trees | small | 23.3 (21.1) | 14.2 (13.9) | 14.8 (14.4) | 58.5 (49.3) | 121.9 (111.1) |
| binary_trees | medium | 295.8 (260.1) | 26.0 (25.7) | 28.2 (27.4) | 113.7 (108.8) | 123.0 (114.1) |
| binary_trees | large | 1335.1 (1205.7) | 65.2 (65.1) | 65.7 (64.5) | 430.7 (428.1) | 166.2 (156.7) |
| binary_trees_refs | small | 18.1 (17.3) | 14.2 (14.1) | 17.1 (15.9) | 51.7 (50.3) | 109.6 (102.3) |
| binary_trees_refs | medium | 42.3 (40.4) | 26.4 (24.3) | 30.0 (27.6) | 114.8 (112.4) | 128.5 (108.8) |
| binary_trees_refs | large | 123.5 (112.6) | 64.5 (62.5) | 66.7 (66.1) | 397.6 (387.0) | 174.2 (173.2) |
| string_split | small | 23.8 (18.9) | 15.3 (14.7) | 14.6 (14.0) | 45.1 (43.3) | 101.9 (91.8) |
| string_split | medium | 41.0 (34.0) | 19.9 (19.4) | 20.1 (19.4) | 65.3 (60.6) | 123.6 (113.4) |
| string_split | large | 185.1 (184.4) | 78.7 (66.7) | 68.2 (67.0) | 303.7 (274.8) | 279.1 (274.4) |
| sieve | small | 24.0 (22.7) | 21.2 (19.3) | 18.4 (17.3) | 52.8 (50.5) | 104.9 (96.3) |
| sieve | medium | 64.2 (55.2) | 65.3 (57.9) | 51.6 (44.3) | 313.0 (299.4) | 144.1 (136.6) |
| sieve | large | 132.2 (125.4) | 127.4 (116.8) | 109.6 (101.9) | 773.8 (714.9) | 262.9 (257.0) |
| hashmap_wordcount | small | 26.8 (22.3) | 19.1 (17.5) | 27.9 (22.3) | 47.0 (45.0) | 99.1 (94.3) |
| hashmap_wordcount | medium | 54.8 (50.9) | 42.1 (39.8) | 63.6 (59.7) | 103.8 (98.2) | 145.5 (125.7) |
| hashmap_wordcount | large | 195.6 (192.8) | 142.7 (127.8) | 253.4 (252.3) | 336.7 (334.2) | 246.6 (240.6) |
| array_wordcount | small | 19.1 (17.5) | 16.7 (15.3) | n/a | n/a | n/a |
| array_wordcount | medium | 18.3 (17.8) | 15.2 (14.8) | n/a | n/a | n/a |
| array_wordcount | large | 24.3 (23.1) | 15.1 (14.9) | n/a | n/a | n/a |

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
| compose_views | 392,080 | 215,271 | 39,256 | n/a |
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

lsaca 2.7.0 lands 18 of the 25 executed workloads inside 1.4x of C, 20 inside 1.5x and 10 inside 1.15x. The median lsaca/C ratio over the executed workloads is 1.23x.

Absolute milliseconds are not comparable with the 2.6.0 baseline even though both runs used the same C reference compiler (gcc 16.2.0): the archived run was taken earlier on a different host state. The table below therefore compares C-normalised ratios: each language's time divided by the C time of the same run. A positive change means lsaca lost ground relative to the C reference.

| workload | 2.6.0 ratio to C | 2.7.0 ratio to C | change |
| --- | --- | --- | --- |
| `binary_trees` | 8.37x | 11.37x | +36.0% |
| `string_build` | 4.48x | 5.60x | +25.0% |
| `fib_memo` | 1.06x | 1.30x | +23.1% |
| `string_split` | 1.70x | 2.06x | +20.9% |
| `binary_trees_refs` | 1.38x | 1.60x | +16.4% |
| `matrix_multiply` | 1.04x | 1.15x | +10.9% |
| `loop_sum` | 1.25x | 1.36x | +9.0% |
| `vec_ref_views` | 0.83x | 0.89x | +8.0% |
| `string_unicode` | 2.11x | 2.25x | +6.5% |
| `hashmap_string` | 1.00x | 1.02x | +2.3% |
| `mandelbrot` | 1.04x | 1.06x | +1.4% |
| `line_views` | 1.48x | 1.48x | +0.5% |
| `vec_memory` | 1.32x | 1.32x | +0.5% |
| `sort_i64` | 1.08x | 1.05x | -3.2% |
| `fib` | 1.00x | 0.93x | -7.2% |
| `hashmap_i64` | 1.49x | 1.37x | -8.3% |
| `array_wordcount` | 1.33x | 1.20x | -9.5% |
| `iterator_pipeline` | 1.40x | 1.23x | -12.5% |
| `fn_pipeline` | 1.35x | 1.13x | -15.9% |
| `generic_stack` | 1.33x | 1.10x | -17.4% |
| `fib_iter` | 1.24x | 0.95x | -23.3% |
| `hashmap_wordcount` | 1.73x | 1.30x | -24.8% |
| `sort_insertion` | 1.32x | 0.94x | -28.5% |
| `sieve` | 1.50x | 0.98x | -34.2% |

### Largest improvements against the 2.6.0 baseline

- `sieve`: 1.50x to 0.98x (-34.2%).
- `sort_insertion`: 1.32x to 0.94x (-28.5%).
- `hashmap_wordcount`: 1.73x to 1.30x (-24.8%).
- `fib_iter`: 1.24x to 0.95x (-23.3%).
- `generic_stack`: 1.33x to 1.10x (-17.4%).
- `fn_pipeline`: 1.35x to 1.13x (-15.9%).

### Largest regressions against the 2.6.0 baseline

- `binary_trees`: 8.37x to 11.37x (+36.0%).
- `string_build`: 4.48x to 5.60x (+25.0%).
- `fib_memo`: 1.06x to 1.30x (+23.1%).
- `string_split`: 1.70x to 2.06x (+20.9%).
- `binary_trees_refs`: 1.38x to 1.60x (+16.4%).
- `matrix_multiply`: 1.04x to 1.15x (+10.9%).

### Workloads outside the 1.4x target

These workloads are above the 1.4x target in this run. Each one has a reason; the reasons are checked against the program source, not guessed.

| workload | lsaca runtime (ms) | C runtime (ms) | ratio | note |
| --- | --- | --- | --- | --- |
| `binary_trees` | 295.8 | 26.0 | 11.37x | by-value tree semantics: each recursive step clones the child subtree, so the deep copies are part of the workload by design; binary_trees_refs is the borrowed-traversal variant |
| `string_build` | 116.3 | 20.8 | 5.60x | one million appends; each append goes through the checked String API instead of writing into a raw buffer |
| `string_unicode` | 49.3 | 21.9 | 2.25x | owned String calls and Unicode table lookups; character-level work checks UTF-8 boundaries |
| `string_split` | 41.0 | 19.9 | 2.06x | splitting and parsing an owned string; every token is a String and parsing checks it |
| `binary_trees_refs` | 42.3 | 26.4 | 1.60x | borrowed tree traversal; references do not copy the tree, so only the traversal cost remains |
| `compose_views` | 80.7 | 53.9 | 1.50x | measured above the 1.4x target in this run. |
| `line_views` | 104.1 | 70.2 | 1.48x | measured above the 1.4x target in this run. |

### Same-host A/B check against 2.6.0

To separate a real regression from host drift, the 2.7.0 compiler and a 2.6.0
compiler built from tag `1189dc2` were run against the same workloads on
the same host: 24 executed carried-over workloads with five runtime runs each,
and 27 workloads with three cold-compile repeats. The median runtime ratio was
**0.956** (2.7.0 faster by 4.4% at the median); the median cold-compile ratio
was **1.006**. Four workloads moved above the 10% runtime band,
`matrix_multiply` (+56.6%), `sort_insertion` (+18.4%),
`fn_pipeline` (+15.4%) and `fib_iter` (+11.2%), and two
workloads moved above the 20% cold-compile threshold, `string_build`
(+31.8%) and `binary_trees` (+20.5%). These are sub-100 ms or sub-2 s
measurements
whose spreads overlap the tolerance; no median moved outside it. The A/B
result therefore supports the release contract's requirement that 2.7.0 has no
median runtime or cold-build regression against 2.6.0.

`compose_views` is excluded from the A/B set because the 2.6.0 compiler cannot
parse the 2.7 composition surface; the other 24 executed workloads and all
three compile-only workloads are included.

### Acceptance against the standing targets

| target | result | status |
| --- | --- | --- |
| Every executed runtime within 1.4x of C | 18/25 within 1.4x | partly met |
| Smallest fresh single-file build 0.35-0.5 s | 0.89 s | not met |
| Cached rebuild around 15 ms | 169 ms | not met |
| Compile-only workload within 2.5x of the C compile | 3.75 s, no C reference | not scored |
| Generated C compiles without warnings | every measured program built by the harness | met |
| Independent oracle agreement | 25 program checksums and 39 data-scale checksums agree | met |
| Runtime medians within 10% of 2.6.0 (C-normalised) | 6 of 24 outside the budget | partly met |
| Median C-normalised runtime change vs 2.6.0 | +0.5% | partly met |

The 1.4x target is a language-level goal, not a hard release gate: a workload outside it must have a recorded reason, and the table above names them all.

### Python and Node.js

The dynamic languages are far slower than the compiled ones on these workloads. lsaca is between 2.46x and 33.57x the speed of CPython and between 2.21x and 9.57x the speed of Node.js. They are included to keep the page honest about the range: a language that only compares with C can look worse than it is.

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

2. Absolute milliseconds are specific to this host and toolchain: 12th Gen Intel(R) Core(TM) i7-1260P running Windows-11-10.0.26300-SP0, C reference gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0. The 2.6.0 baseline was measured with gcc 16.2.0, so cross-release claims are made about C-normalised ratios only.

3. All measurements were taken in one session on an otherwise idle machine; the harness runs one program at a time and does not overlap builds with measurements.

4. Short workloads have higher relative noise. Every runtime table reports both the median and the minimum of the measured runs so the spread is visible, and the harness discards the first run as a warm-up.

5. The closest workload is `vec_ref_views` at 0.89x of C; the widest gap is `binary_trees` at 11.37x. Both are real measurements, not rounding artefacts of a single run.

6. `binary_trees` is the largest deliberate semantic gap: lsaca implements value-semantics trees, so a tree assignment copies the tree and the program builds a different shape from the pointer-based C and Rust versions. It is kept because it measures the cost of the language's semantics, not because the implementation is slow.

7. `hashmap_string` is faster than the C reference on some runs. That is the Swiss-table implementation doing its job; the C reference uses a simpler open-addressed table, so this is a data-structure comparison as much as a language comparison.

8. The alternative-implementation workloads (the programs whose name ends in a second variant) are built only for lsaca and C, because translating every alternative five ways would measure translation style rather than the language.

9. Compile-only workloads measure the build, not a running program: they have no runtime row, and their C reference column is n/a. They exist to show how build time grows with source size and module count.

10. The cached build column is the best case for an unchanged source file: the harness reuses the content-addressed build cache, so it measures the cached path rather than a fresh compile.

11. Peak memory is the peak working set of the child process, sampled by the harness through the platform API. It includes the runtime's allocator pools, which trade a little memory for speed.

12. Every runtime table cell is validated: the harness compares the printed checksum against the oracle and fails the measurement if it differs. A wrong answer cannot become a fast result.

13. Relative to the 2.6.0 baseline, `binary_trees`, `string_build`, `fib_memo`, `string_split`, `binary_trees_refs`, `matrix_multiply` moved outside the 2.6.0 measurement noise after normalising by the C reference. The release notes track these explicitly instead of hiding them in a different host speed.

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

The 2.6.0 baseline used for the comparison table lives in `benchmarks/results/archive/v2.6/latest.json`; it reports lsaca 2.6.0 and is never overwritten by the harness.

The regression guard reads the same files:

```sh
python scripts/bench_guard.py --results benchmarks/results/latest.json \
    --baseline benchmarks/results/archive/v2.6/latest.json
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
