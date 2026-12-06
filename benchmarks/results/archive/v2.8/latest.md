# lsaca cross-language benchmarks

Generated: 2026-12-06T12:43:00+08:00
Harness: python scripts/bench.py (see benchmarks/README.md)

## Environment

- OS: Windows-11-10.0.26300-SP0
- CPU: 12th Gen Intel(R) Core(TM) i7-1260P (16 logical CPUs)
- RAM: 15.63 GiB
- lsaca: lsaca 2.8.0 (target\bench-tools\lsaca.exe)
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

> lsaca cold build: the default `lsaca build -r`, repeated --compile-repeats times (default 3), each repeat starting from a fresh LSACA_CACHE_DIR. Since 1.2 the default build back end is the compiler's built-in direct C compiler back end: it emits the generated C and compiles it together with the cached runtime translation units using gcc. The cached build repeats the command against the same cache directory (the runtime objects and the content-addressed project are reused, so it mostly just re-links). The compiler still supports the older CMake + Ninja path via `lsaca build -r --cmake`; the harness does not measure it by default. Cold and cached compile times are medians of --compile-repeats runs (default 3); latest.json stores every run plus the minimum and maximum.

> compile_large, modules_compile, package_compile: compile-only workload(s). They measure how the lsaca build time scales with program size and project layout; they are not executed in the runtime or peak-memory tables.

> modules_compile is a multi-module program built from its crate root file, which loads the sibling module files; package_compile is a package with path dependencies built in package mode (no file argument; the manifest is discovered from the package directory).

## Runtime (median (min), milliseconds; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 35.6 (33.6) | 19.9 (18.4) | 14.7 (13.9) | 15.0 (14.6) | 109.7 (102.4) | 20.7 (20.0) | 53.1 (51.9) | 87.8 (80.8) | 261.9 (211.3) | 71.5 (65.3) | 40.1 (36.4) | 19.3 (18.3) | 20.0 (19.0) | 289.2 (262.4) | 45.0 (41.7) | 31.8 (30.3) | 48.8 (46.0) | 43.4 (39.4) | 19.0 (16.9) | 41.6 (39.8) | 16.0 (15.1) | 23.4 (22.7) | 28.0 (25.6) | 57.9 (54.9) | 467.5 (397.3) | 654.6 (549.9) |
| C (gcc -O2) | 65.4 (58.7) | 15.0 (12.9) | 15.1 (12.2) | 16.1 (14.6) | 19.2 (18.4) | 18.9 (18.6) | 52.2 (50.1) | 62.7 (59.6) | 83.7 (81.6) | 45.4 (42.9) | 34.8 (34.1) | 15.8 (13.6) | 17.7 (17.1) | 22.0 (20.3) | 23.3 (22.8) | 19.4 (18.4) | 47.1 (41.7) | 38.1 (37.2) | 17.2 (15.6) | 30.8 (29.7) | 13.0 (12.0) | 22.6 (20.8) | 36.0 (27.5) | 25.4 (24.2) | 258.3 (250.3) | 538.5 (499.9) |
| Rust (rustc -O) | 24.7 (24.2) | n/a | n/a | 12.8 (12.2) | 73.5 (70.5) | 21.4 (20.8) | n/a | n/a | n/a | n/a | 35.5 (32.8) | n/a | 14.8 (13.7) | 25.0 (23.5) | 24.8 (23.4) | 17.0 (16.4) | 37.0 (35.6) | 36.8 (35.3) | 20.0 (17.3) | 58.2 (53.9) | n/a | 26.3 (22.5) | 23.9 (23.1) | 23.2 (22.5) | 368.5 (343.1) | 563.7 (544.1) |
| Python 3 | 1671.9 (1313.3) | n/a | n/a | 334.8 (305.6) | 209.9 (207.1) | 357.0 (309.9) | n/a | n/a | n/a | n/a | 419.9 (381.3) | n/a | 545.3 (523.4) | 104.7 (97.3) | 99.2 (97.6) | 73.8 (59.0) | 301.6 (281.6) | 944.9 (889.4) | 150.9 (134.4) | 103.0 (87.6) | n/a | 307.7 (284.8) | 79.4 (76.8) | 222.1 (216.2) | 2271.9 (1693.2) | 1217.0 (1164.8) |
| Node.js | 173.4 (165.1) | n/a | n/a | 129.7 (115.6) | 157.5 (143.0) | 228.9 (218.5) | n/a | n/a | n/a | n/a | 130.1 (124.1) | n/a | 118.4 (108.0) | 91.6 (84.9) | 94.1 (90.7) | 112.9 (110.9) | 130.0 (121.8) | 126.1 (120.8) | 128.5 (120.8) | 135.7 (128.7) | n/a | 118.4 (111.4) | 151.4 (139.2) | 230.8 (207.4) | 1753.0 (1672.9) | 947.2 (886.3) |

## Peak memory (MiB, peak working set; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 4.5 | 4.5 | 4.5 | 4.5 | 11.0 | 19.3 | 65.1 | 39.1 | 63.5 | 66.4 | 7.0 | 4.5 | 4.7 | 52.3 | 16.2 | 9.8 | 19.3 | 4.5 | 11.7 | 4.7 | 4.5 | 13.1 | 4.6 | 5.6 | 55.8 | 30.0 |
| C (gcc -O2) | 4.0 | 4.0 | 4.0 | 4.0 | 7.3 | 18.8 | 64.6 | 12.8 | 43.2 | 51.8 | 5.0 | 4.0 | 4.3 | 7.6 | 7.6 | 4.0 | 18.8 | 4.0 | 11.1 | 4.2 | 4.0 | 12.5 | 4.0 | 4.3 | 52.4 | 19.6 |
| Rust (rustc -O) | 4.1 | n/a | n/a | 4.1 | 7.4 | 18.9 | n/a | n/a | n/a | n/a | 5.2 | n/a | 4.2 | 7.7 | 7.7 | 4.4 | 18.9 | 4.1 | 11.2 | 4.4 | n/a | 12.6 | 4.1 | 4.7 | 55.8 | 19.7 |
| Python 3 | 10.9 | n/a | n/a | 10.9 | 73.6 | 142.7 | n/a | n/a | n/a | n/a | 20.3 | n/a | 13.5 | 21.0 | 21.0 | 17.0 | 26.2 | 11.0 | 49.2 | 11.3 | n/a | 54.1 | 11.0 | 26.9 | 113.3 | 38.0 |
| Node.js | 43.2 | n/a | n/a | 45.6 | 93.5 | 128.1 | n/a | n/a | n/a | n/a | 51.9 | n/a | 47.3 | 52.8 | 52.5 | 53.7 | 59.8 | 45.9 | 56.1 | 46.7 | n/a | 74.8 | 40.5 | 65.2 | 116.9 | 91.4 |

## Runtime by data scale (median (min), milliseconds; lower is better)

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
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

## Independent oracles

> scripts/oracles.py reimplements every executed workload and recomputes its checksum line without running lsaca: 26 program checksums and 39 data-scale checksums agree with the expected output (mismatches: 0).

## Workloads

- fib: recursive fibonacci(30), called 10 times, checksummed; expected stdout checksum=8320400
- fib_iter: iterative fibonacci(30) with two rolling values, called 10 times; alternative implementation with the same checksum as fib; expected stdout checksum=8320400
- fib_memo: recursive fibonacci(30) with a memo table, called 10 times; alternative implementation with the same checksum as fib; expected stdout checksum=8320400
- loop_sum: integer sum 1..=8,000,000; expected stdout checksum=32000004000000
- string_build: append 1,000,000 numeric tokens (i % 1000) to a string; checksum is length,sum-of-token-values; expected stdout checksum=3890000,499500000
- vec_memory: build a vector of 1,000,000 Point{x=i64, y=i64}, then checksum; expected stdout checksum=1499998500000
- vec_ref_views: build a 4,000,000-element Vec<i64>, view every element through Vec<&i64> pushed from a borrowed iteration, sum by index and by iteration, then copy the last view out with pop; checksum is the indexed sum plus the last element, and the iterated sum; expected stdout checksum=8000001999999,7999998000000
- line_views: build 300,000 decimal lines as Vec<String>, index them through Vec<&String>, store the views in a struct with Option<&String> and Result<&String, i64> fields, then fold every line length; checksum is the total digit count, the line count and the first line length counted as an option and as a result; expected stdout checksum=1688890,300000,2
- map_ref_views: build a 1,000,000-element Vec<i64> and borrow every element through a HashMap<i64, &i64> value, sum by keyed lookup and by iterating the map values; checksum is the keyed sum and the iterated sum; expected stdout checksum=1499991500000,1499991500000
- compose_views: build a 2,000,000-element Vec<i64>, view it through Vec<Entry<'a>> with a borrowed field, collect Vec<&i64> from the owned values, call a closure that captures a reference, and sum a Vec<(&i64, i64)>; checksum is the weighted entry sum, the collected sum, the closure total, the tuple total and the first value; expected stdout checksum=5999995000000,1999999000000,1999999000000,5,0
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

