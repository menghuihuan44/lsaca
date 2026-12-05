# lsaca cross-language benchmarks

Generated: 2026-12-05T15:52:28+08:00
Harness: python scripts/bench.py (see benchmarks/README.md)

## Environment

- OS: Windows-11-10.0.26300-SP0
- CPU: 12th Gen Intel(R) Core(TM) i7-1260P (16 logical CPUs)
- RAM: 15.63 GiB
- lsaca: lsaca 2.6.0 (target\bench-tools\lsaca.exe)
- lsaca build backend: direct C compiler back end (default; --cmake available)
- gcc: gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0
- rustc: rustc 1.100.0 (0ef1bc386 2026-11-09)
- Python: Python 3.14.10
- Node.js: v26.13.0
- cmake: cmake version 4.1.0
- ninja: 1.13.2
- lsaca build mode: official

## Compile time (seconds, median of 3 runs; lower is better)

| program | lsaca cold build (default back end) | lsaca cached build | lsaca emit-c + gcc | gcc -O2 | rustc -O | Python 3 | Node.js |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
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

> lsaca cold build: the default `lsaca build -r`, repeated --compile-repeats times (default 3), each repeat starting from a fresh LSACA_CACHE_DIR. Since 1.2 the default build back end is the compiler's built-in direct C compiler back end: it emits the generated C and compiles it together with the cached runtime translation units using gcc. The cached build repeats the command against the same cache directory (the runtime objects and the content-addressed project are reused, so it mostly just re-links). The compiler still supports the older CMake + Ninja path via `lsaca build -r --cmake`; the harness does not measure it by default. Cold and cached compile times are medians of --compile-repeats runs (default 3); latest.json stores every run plus the minimum and maximum.

> compile_large, modules_compile, package_compile: compile-only workload(s). They measure how the lsaca build time scales with program size and project layout; they are not executed in the runtime or peak-memory tables.

> modules_compile is a multi-module program built from its crate root file, which loads the sibling module files; package_compile is a package with path dependencies built in package mode (no file argument; the manifest is discovered from the package directory).

## Runtime (median (min), milliseconds; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 33.6 (31.6) | 19.8 (19.1) | 15.7 (14.1) | 22.3 (17.7) | 111.1 (98.7) | 36.2 (32.2) | 54.4 (45.2) | 103.8 (87.6) | 48.5 (39.3) | 24.0 (17.5) | 22.3 (18.6) | 240.4 (216.5) | 46.7 (40.2) | 36.4 (29.2) | 68.6 (62.2) | 40.5 (35.9) | 24.7 (19.2) | 54.3 (42.1) | 16.0 (15.0) | 22.7 (18.1) | 16.2 (13.7) | 40.3 (37.3) | 258.5 (229.7) | 238.3 (206.0) |
| C (gcc -O2) | 33.7 (31.1) | 16.0 (13.4) | 14.8 (13.2) | 17.8 (13.8) | 24.8 (22.3) | 27.5 (24.4) | 65.8 (58.8) | 70.3 (52.8) | 44.8 (40.2) | 18.2 (15.4) | 21.4 (18.8) | 28.7 (26.2) | 33.9 (26.0) | 21.4 (19.7) | 45.9 (43.9) | 38.9 (34.8) | 17.6 (16.2) | 31.4 (30.0) | 12.1 (11.1) | 17.1 (15.9) | 12.0 (10.2) | 19.1 (16.0) | 173.5 (169.0) | 238.9 (208.9) |
| Rust (rustc -O) | 27.5 (22.2) | n/a | n/a | 25.8 (25.5) | 92.3 (91.3) | 30.1 (29.2) | n/a | n/a | 44.1 (42.3) | n/a | 19.0 (17.6) | 33.0 (28.6) | 35.5 (31.2) | 20.6 (18.0) | 51.4 (41.8) | 42.8 (33.6) | 21.5 (17.1) | 58.0 (53.9) | n/a | 18.8 (16.0) | 14.0 (11.4) | 15.9 (14.8) | 232.4 (207.3) | 282.6 (265.8) |
| Python 3 | 1438.0 (1200.3) | n/a | n/a | 505.5 (412.7) | 260.4 (223.4) | 327.9 (299.0) | n/a | n/a | 658.9 (573.1) | n/a | 707.1 (570.1) | 130.8 (118.7) | 131.0 (112.4) | 68.1 (58.1) | 344.2 (318.4) | 1305.8 (1059.5) | 145.7 (136.4) | 96.4 (91.1) | n/a | 247.5 (233.3) | 39.3 (36.5) | 160.3 (150.8) | 1321.6 (1284.4) | 737.4 (703.5) |
| Node.js | 210.7 (180.0) | n/a | n/a | 152.9 (134.8) | 178.6 (160.1) | 208.7 (194.8) | n/a | n/a | 190.0 (151.2) | n/a | 162.6 (154.9) | 117.7 (109.9) | 135.7 (130.3) | 121.9 (99.2) | 160.7 (147.7) | 163.4 (113.0) | 122.0 (112.0) | 109.5 (98.3) | n/a | 104.9 (98.2) | 110.2 (90.7) | 145.1 (136.3) | 711.3 (599.7) | 667.7 (597.9) |

## Peak memory (MiB, peak working set; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 4.6 | 4.6 | 4.6 | 4.6 | 11.1 | 19.3 | 65.2 | 39.3 | 7.1 | 4.6 | 4.7 | 52.4 | 16.3 | 9.9 | 19.4 | 4.6 | 11.7 | 4.8 | 4.6 | 13.1 | 4.6 | 5.7 | 55.9 | 30.0 |
| C (gcc -O2) | 4.1 | 4.1 | 4.1 | 4.1 | 7.3 | 18.9 | 64.6 | 12.8 | 5.1 | 4.1 | 4.4 | 7.7 | 7.7 | 4.1 | 18.9 | 4.1 | 11.2 | 4.3 | 4.1 | 12.6 | 4.1 | 4.4 | 52.5 | 19.7 |
| Rust (rustc -O) | 4.2 | n/a | n/a | 4.2 | 7.5 | 18.9 | n/a | n/a | 5.2 | n/a | 4.5 | 7.7 | 7.8 | 4.4 | 19.0 | 4.2 | 11.3 | 4.5 | n/a | 12.7 | 4.2 | 4.8 | 55.9 | 19.8 |
| Python 3 | 11.0 | n/a | n/a | 11.0 | 74.5 | 142.7 | n/a | n/a | 20.3 | n/a | 13.6 | 21.0 | 21.1 | 17.1 | 26.3 | 11.1 | 49.3 | 11.4 | n/a | 54.2 | 11.0 | 26.2 | 113.5 | 38.2 |
| Node.js | 43.0 | n/a | n/a | 45.2 | 93.6 | 152.7 | n/a | n/a | 51.9 | n/a | 47.5 | 52.3 | 52.8 | 53.7 | 59.8 | 45.6 | 56.2 | 46.8 | n/a | 75.0 | 40.4 | 66.8 | 116.9 | 91.3 |

## Runtime by data scale (median (min), milliseconds; lower is better)

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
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

> The medium scale reuses the primary measurement above (default arguments); the small and large scales pass explicit arguments, listed under Data scales below.

## Artifact sizes (bytes)

| program | lsaca executable (bytes) | lsaca generated C (bytes) | C executable (bytes) | Rust executable (bytes) |
| --- | ---: | ---: | ---: | ---: |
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

## Independent oracles

> scripts/oracles.py reimplements every executed workload and recomputes its checksum line without running lsaca: 24 program checksums and 39 data-scale checksums agree with the expected output (mismatches: 0).

## Workloads

- fib: recursive fibonacci(30), called 10 times, checksummed; expected stdout checksum=8320400
- fib_iter: iterative fibonacci(30) with two rolling values, called 10 times; alternative implementation with the same checksum as fib; expected stdout checksum=8320400
- fib_memo: recursive fibonacci(30) with a memo table, called 10 times; alternative implementation with the same checksum as fib; expected stdout checksum=8320400
- loop_sum: integer sum 1..=8,000,000; expected stdout checksum=32000004000000
- string_build: append 1,000,000 numeric tokens (i % 1000) to a string; checksum is length,sum-of-token-values; expected stdout checksum=3890000,499500000
- vec_memory: build a vector of 1,000,000 Point{x=i64, y=i64}, then checksum; expected stdout checksum=1499998500000
- vec_ref_views: build a 4,000,000-element Vec<i64>, view every element through Vec<&i64> pushed from a borrowed iteration, sum by index and by iteration, then copy the last view out with pop; checksum is the indexed sum plus the last element, and the iterated sum; expected stdout checksum=8000001999999,7999998000000
- line_views: build 300,000 decimal lines as Vec<String>, index them through Vec<&String>, store the views in a struct with Option<&String> and Result<&String, i64> fields, then fold every line length; checksum is the total digit count, the line count and the first line length counted as an option and as a result; expected stdout checksum=1688890,300000,2
- sort_i64: sort 200,000 pseudo-random i64 values with an iterative quicksort written in the language; checksum is first,last,sum; expected stdout checksum=21749,2147481261,214813518297651
- sort_insertion: insertion sort over the same 1,000 pseudo-random i64 values as sort_i64; alternative implementation for small inputs, checksum is first,last,sum; expected stdout checksum=91125,2140623151,1054904362226
- matrix_multiply: multiply two 160x160 i64 matrices with the naive triple loop; checksum is the sum of the result entries; expected stdout checksum=1018924712000
- binary_trees: build a perfect binary tree of depth 16 (131,071 nodes) and sum all payloads; expected stdout checksum=2147450880
- binary_trees_refs: the same perfect binary tree of depth 16 (131,071 nodes) as binary_trees, but summed through borrowed references (&Option<Box<Node>>) instead of by value, so the traversal does not copy the tree; checksum matches binary_trees; expected stdout checksum=2147450880
- string_split: build a 194,500-byte comma-separated numeric string, split it on commas, parse every token and sum; checksum is len,count,sum; expected stdout checksum=194500,50000,24975000
- sieve: sieve of Eratosthenes: count the primes below 2,000,000; expected stdout checksum=148933
- mandelbrot: 600x400 Mandelbrot escape-time grid, at most 100 iterations per pixel; checksum is the sum of iteration counts; expected stdout checksum=6282265
- iterator_pipeline: run 1,000,000 i64 values through the lazy chain filter(even).map(x * x).fold(0, add) and print the folded sum; measures iterator adapter overhead against a hand-written loop; expected stdout checksum=166666166667000000
- hashmap_wordcount: count 200,000 deterministic words drawn from a 4,096-word alphabet in a hash map, then fold the squared counts; checksum is the sum of squared counts, the number of distinct keys and the highest frequency (order-independent); expected stdout checksum=9766208,4096,49
- array_wordcount: count the same 200,000 deterministic words as hashmap_wordcount in a flat indexed array of 4,096 counters instead of a hash map; alternative implementation, same checksum; expected stdout checksum=9766208,4096,49
- generic_stack: the same generic stack instantiated for i64 and for String: push/pop 1,000,000 integers and 1,000 strings; checksum is integer sum and total string byte length; expected stdout checksum=499999500000,5900
- fn_pipeline: rule records that carry a label String and a fn(i64) -> i64 value in one struct, applied 1,000 times each plus a clone of the first rule; checksum is the result sum and total label byte length; expected stdout checksum=53637,22
- string_unicode: build a 120,000-scalar mixed ASCII/Unicode string one char at a time, fold every scalar from iteration and from 1,000 random char_at accesses, apply full-Unicode to_uppercase, slice on character boundaries, push/pop and extend; checksum is char count, byte length and the folded scalar checksum; expected stdout checksum=3357,6921,368454760
- hashmap_i64: 1,000,000 integer-key inserts, 1,000,000 present lookups, 1,000,000 absent lookups and 100,000 deletions in a hash map; checksum is the folded value sum, the final length and the number of successful lookups; expected stdout checksum=821060469,900000,1000000
- hashmap_string: 200,000 distinct generated String keys inserted into a hash map, then 200,000 present lookups, 200,000 absent lookups (folding the bytes of each absent key) and 20,000 deletions; checksum is the folded value sum, the final length and the number of successful lookups; expected stdout checksum=794025725,180000,200000
- compile_large: generated 4,511-line lsaca source (450 functions) used to measure how the lsaca build time scales with program size; compile-only (expected stdout checksum=14655037, not measured by this harness)
- modules_compile: multi-module program: one crate root (main.ls) plus eight sibling module files, about 3,600 lines in total, with structs, enums, generics, trait impls, strings, vectors and hash maps; used to measure the multi-file build path; compile-only (expected stdout checksum=547598677, not measured by this harness)
- package_compile: package with path dependencies: the binary package compile_app plus the library packages util_a and util_b (util_b depends on util_a), about 1,090 lines spread over thirteen files, used to measure package-mode builds; compile-only (expected stdout checksum=417367897, not measured by this harness)

## Data scales

- fib: small: args 20 10 -> checksum=67650; medium: args (default) -> checksum=8320400; large: args 31 10 -> checksum=13462690
- fib_iter: small: args 20 10 -> checksum=67650; medium: args (default) -> checksum=8320400; large: args 31 10 -> checksum=13462690
- fib_memo: small: args 20 10 -> checksum=67650; medium: args (default) -> checksum=8320400; large: args 31 10 -> checksum=13462690
- loop_sum: small: args 1000000 -> checksum=500000500000; medium: args (default) -> checksum=32000004000000; large: args 12000000 -> checksum=72000006000000
- string_build: small: args 10000 -> checksum=38900,4995000; medium: args (default) -> checksum=3890000,499500000; large: args 4000000 -> checksum=15560000,1998000000
- sort_i64: small: args 1000 -> checksum=91125,2140623151,1054904362226; medium: args (default) -> checksum=21749,2147481261,214813518297651; large: args 500000 -> checksum=9862,2147481261,537547986243832
- sort_insertion: small: args 250 -> checksum=5639553,2140623151,264749012456; medium: args (default) -> checksum=91125,2140623151,1054904362226; large: args 4000 -> checksum=30903,2147411439,4335208945477
- binary_trees: small: args 10 -> checksum=523776; medium: args (default) -> checksum=2147450880; large: args 18 -> checksum=34359607296
- binary_trees_refs: small: args 10 -> checksum=523776; medium: args (default) -> checksum=2147450880; large: args 18 -> checksum=34359607296
- string_split: small: args 1000 -> checksum=3890,1000,499500; medium: args (default) -> checksum=194500,50000,24975000; large: args 500000 -> checksum=1945000,500000,249750000
- sieve: small: args 100000 -> checksum=9592; medium: args (default) -> checksum=148933; large: args 5000000 -> checksum=348513
- hashmap_wordcount: small: args 10000 -> checksum=25424,4096,3; medium: args (default) -> checksum=9766208,4096,49; large: args 1000000 -> checksum=244141120,4096,245
- array_wordcount: small: args 10000 -> checksum=25424,4096,3; medium: args (default) -> checksum=9766208,4096,49; large: args 1000000 -> checksum=244141120,4096,245

