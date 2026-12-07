# lsaca cross-language benchmarks

Generated: 2026-12-07T19:16:14+08:00
Harness: python scripts/bench.py (see benchmarks/README.md)

## Environment

- OS: Windows-11-10.0.26300-SP0
- CPU: 12th Gen Intel(R) Core(TM) i7-1260P (16 logical CPUs)
- RAM: 15.63 GiB
- lsaca: lsaca 2.9.0 (target\bench-tools\lsaca.exe)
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

> lsaca cold build: the default `lsaca build -r`, repeated --compile-repeats times (default 3), each repeat starting from a fresh LSACA_CACHE_DIR. Since 1.2 the default build back end is the compiler's built-in direct C compiler back end: it emits the generated C and compiles it together with the cached runtime translation units using gcc. The cached build repeats the command against the same cache directory (the runtime objects and the content-addressed project are reused, so it mostly just re-links). The compiler still supports the older CMake + Ninja path via `lsaca build -r --cmake`; the harness does not measure it by default. Cold and cached compile times are medians of --compile-repeats runs (default 3); latest.json stores every run plus the minimum and maximum.

> compile_large, modules_compile, package_compile: compile-only workload(s). They measure how the lsaca build time scales with program size and project layout; they are not executed in the runtime or peak-memory tables.

> modules_compile is a multi-module program built from its crate root file, which loads the sibling module files; package_compile is a package with path dependencies built in package mode (no file argument; the manifest is discovered from the package directory).

## Runtime (median (min), milliseconds; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 51.2 (44.4) | 25.8 (23.1) | 23.3 (22.6) | 30.8 (28.5) | 162.5 (155.1) | 36.0 (33.4) | 77.0 (74.5) | 117.1 (108.9) | 408.1 (378.7) | 121.0 (112.2) | 48.5 (43.0) | 16.5 (15.1) | 18.8 (17.1) | 354.3 (327.4) | 54.4 (48.8) | 37.2 (34.5) | 53.9 (51.0) | 48.5 (46.6) | 23.2 (22.7) | 61.8 (56.5) | 23.1 (22.3) | 31.9 (30.9) | 20.5 (20.0) | 49.6 (47.9) | 423.4 (382.0) | 332.8 (315.3) |
| C (gcc -O2) | 47.4 (41.9) | 17.3 (16.4) | 17.3 (16.7) | 31.4 (23.7) | 25.2 (23.9) | 29.2 (26.4) | 82.7 (71.9) | 87.5 (82.3) | 108.6 (101.0) | 77.0 (71.9) | 39.8 (37.1) | 12.2 (12.0) | 15.6 (14.9) | 35.9 (34.0) | 30.5 (29.1) | 25.8 (23.3) | 53.6 (48.1) | 44.7 (44.0) | 22.2 (21.3) | 45.5 (38.7) | 20.2 (19.1) | 27.8 (26.1) | 17.2 (15.2) | 22.2 (21.2) | 272.7 (263.4) | 297.7 (281.0) |
| Rust (rustc -O) | 22.1 (20.5) | n/a | n/a | 20.8 (20.0) | 133.9 (111.3) | 37.2 (32.9) | n/a | n/a | n/a | n/a | 37.2 (35.7) | n/a | 15.8 (15.3) | 38.3 (32.8) | 30.8 (30.0) | 25.6 (22.8) | 53.0 (51.9) | 52.1 (43.3) | 26.7 (26.2) | 83.6 (77.8) | n/a | 28.4 (24.6) | 18.1 (17.5) | 28.8 (26.7) | 344.3 (334.4) | 401.6 (385.8) |
| Python 3 | 1583.9 (1538.9) | n/a | n/a | 570.2 (501.6) | 372.8 (322.1) | 540.1 (501.8) | n/a | n/a | n/a | n/a | 472.7 (442.5) | n/a | 865.2 (475.2) | 140.8 (123.6) | 133.5 (126.8) | 77.3 (73.3) | 395.9 (377.0) | 1319.4 (1275.3) | 212.5 (204.3) | 141.0 (111.1) | n/a | 362.0 (350.1) | 55.8 (49.0) | 220.3 (198.3) | 1517.3 (1504.6) | 852.0 (810.1) |
| Node.js | 269.3 (253.5) | n/a | n/a | 167.2 (156.2) | 232.0 (209.6) | 318.2 (289.0) | n/a | n/a | n/a | n/a | 144.9 (135.1) | n/a | 166.4 (153.7) | 131.2 (120.6) | 140.8 (126.1) | 138.4 (119.7) | 155.9 (152.2) | 137.9 (127.1) | 162.0 (142.0) | 170.4 (160.5) | n/a | 148.9 (131.2) | 116.8 (113.2) | 212.4 (189.2) | 1269.7 (1159.8) | 724.9 (698.1) |

## Peak memory (MiB, peak working set; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 4.6 | 4.6 | 4.6 | 4.6 | 11.1 | 19.4 | 65.2 | 39.1 | 63.7 | 66.5 | 7.2 | 4.6 | 4.7 | 52.4 | 16.3 | 9.9 | 19.4 | 4.6 | 11.7 | 4.8 | 4.6 | 13.1 | 4.6 | 5.7 | 56.0 | 30.1 |
| C (gcc -O2) | 4.1 | 4.1 | 4.1 | 4.1 | 7.4 | 18.9 | 64.6 | 12.8 | 43.2 | 51.9 | 5.1 | 4.1 | 4.4 | 7.7 | 7.7 | 4.1 | 18.9 | 4.1 | 11.2 | 4.3 | 4.1 | 12.6 | 4.1 | 4.4 | 52.5 | 19.7 |
| Rust (rustc -O) | 4.2 | n/a | n/a | 4.2 | 7.4 | 18.9 | n/a | n/a | n/a | n/a | 5.2 | n/a | 4.3 | 7.7 | 7.7 | 4.4 | 19.0 | 4.2 | 11.3 | 4.5 | n/a | 12.7 | 4.2 | 4.8 | 55.9 | 19.8 |
| Python 3 | 11.0 | n/a | n/a | 11.0 | 74.5 | 142.8 | n/a | n/a | n/a | n/a | 21.4 | n/a | 13.6 | 21.1 | 21.0 | 16.9 | 26.2 | 11.1 | 49.3 | 11.4 | n/a | 54.2 | 11.1 | 26.2 | 113.4 | 38.1 |
| Node.js | 43.2 | n/a | n/a | 45.8 | 93.5 | 128.2 | n/a | n/a | n/a | n/a | 52.3 | n/a | 47.6 | 52.5 | 52.8 | 53.6 | 59.9 | 45.7 | 56.2 | 47.0 | n/a | 75.0 | 40.6 | 65.1 | 116.9 | 91.7 |

## Runtime by data scale (median (min), milliseconds; lower is better)

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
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

