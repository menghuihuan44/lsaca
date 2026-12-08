# lsaca cross-language benchmarks

Generated: 2026-12-07T22:29:01+08:00
Harness: python scripts/bench.py (see benchmarks/README.md)

## Environment

- OS: Windows-11-10.0.26300-SP0
- CPU: 12th Gen Intel(R) Core(TM) i7-1260P (16 logical CPUs)
- RAM: 15.63 GiB
- lsaca: lsaca 3.0.0 (target\bench-tools\lsaca.exe)
- lsaca build backend: direct C compiler back end (default; --cmake available)
- gcc: gcc.EXE (Rev6, Built by MSYS2 project) 16.2.0
- rustc: rustc 1.100.1 (20ddd0171 2026-11-25)
- Python: Python 3.14.10
- Node.js: v26.13.0
- cmake: cmake version 4.1.0
- ninja: 1.13.2
- lsaca build mode: official

## Compile time (seconds, median of 3 runs; lower is better)

| program | lsaca cold build (default back end) | lsaca cached build | lsaca emit-c + gcc | gcc -O2 | rustc -O | Python 3 | Node.js |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| fib | 0.926 | 0.162 | n/a | 0.370 | 0.450 | n/a | n/a |
| fib_iter | 0.794 | 0.146 | n/a | 0.288 | n/a | n/a | n/a |
| fib_memo | 0.796 | 0.125 | n/a | 0.398 | n/a | n/a | n/a |
| loop_sum | 0.920 | 0.174 | n/a | 0.334 | 0.483 | n/a | n/a |
| string_build | 0.874 | 0.157 | n/a | 0.327 | 0.557 | n/a | n/a |
| vec_memory | 0.723 | 0.148 | n/a | 0.316 | 0.333 | n/a | n/a |
| vec_ref_views | 0.826 | 0.144 | n/a | 0.318 | n/a | n/a | n/a |
| line_views | 0.860 | 0.138 | n/a | 0.333 | n/a | n/a | n/a |
| map_ref_views | 1.093 | 0.172 | n/a | 0.321 | n/a | n/a | n/a |
| compose_views | 2.383 | 0.216 | n/a | 0.395 | n/a | n/a | n/a |
| sort_i64 | 0.953 | 0.164 | n/a | 0.358 | 0.566 | n/a | n/a |
| sort_insertion | 0.817 | 0.146 | n/a | 0.366 | n/a | n/a | n/a |
| matrix_multiply | 0.894 | 0.144 | n/a | 0.325 | 0.350 | n/a | n/a |
| binary_trees | 0.947 | 0.164 | n/a | 0.340 | 0.503 | n/a | n/a |
| binary_trees_refs | 1.155 | 0.214 | n/a | 0.457 | 0.538 | n/a | n/a |
| string_split | 1.133 | 0.170 | n/a | 0.489 | 0.691 | n/a | n/a |
| sieve | 0.858 | 0.153 | n/a | 0.393 | 0.653 | n/a | n/a |
| mandelbrot | 0.720 | 0.148 | n/a | 0.275 | 0.325 | n/a | n/a |
| iterator_pipeline | 3.112 | 0.189 | n/a | 0.359 | 0.424 | n/a | n/a |
| hashmap_wordcount | 1.343 | 0.193 | n/a | 0.442 | 0.680 | n/a | n/a |
| array_wordcount | 0.886 | 0.156 | n/a | 0.403 | n/a | n/a | n/a |
| generic_stack | 1.126 | 0.171 | n/a | 0.393 | 0.624 | n/a | n/a |
| fn_pipeline | 2.524 | 0.190 | n/a | 0.339 | 0.421 | n/a | n/a |
| string_unicode | 1.066 | 0.218 | n/a | 0.522 | 0.663 | n/a | n/a |
| hashmap_i64 | 1.017 | 0.174 | n/a | 0.460 | 0.853 | n/a | n/a |
| hashmap_string | 1.202 | 0.244 | n/a | 0.453 | 0.808 | n/a | n/a |
| compile_large (compile-only) | 3.672 | 1.360 | n/a | n/a | n/a | n/a | n/a |
| modules_compile (compile-only) | 5.616 | 1.143 | n/a | n/a | n/a | n/a | n/a |
| package_compile (compile-only) | 2.671 | 0.305 | n/a | n/a | n/a | n/a | n/a |

> lsaca cold build: the default `lsaca build -r`, repeated --compile-repeats times (default 3), each repeat starting from a fresh LSACA_CACHE_DIR. Since 1.2 the default build back end is the compiler's built-in direct C compiler back end: it emits the generated C and compiles it together with the cached runtime translation units using gcc. The cached build repeats the command against the same cache directory (the runtime objects and the content-addressed project are reused, so it mostly just re-links). The compiler still supports the older CMake + Ninja path via `lsaca build -r --cmake`; the harness does not measure it by default. Cold and cached compile times are medians of --compile-repeats runs (default 3); latest.json stores every run plus the minimum and maximum.

> compile_large, modules_compile, package_compile: compile-only workload(s). They measure how the lsaca build time scales with program size and project layout; they are not executed in the runtime or peak-memory tables.

> modules_compile is a multi-module program built from its crate root file, which loads the sibling module files; package_compile is a package with path dependencies built in package mode (no file argument; the manifest is discovered from the package directory).

## Runtime (median (min), milliseconds; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 33.0 (29.7) | 15.7 (13.7) | 11.7 (11.0) | 21.3 (18.1) | 90.3 (83.5) | 18.9 (17.1) | 46.3 (43.5) | 73.9 (64.4) | 245.9 (229.7) | 75.6 (73.5) | 40.3 (39.4) | 14.8 (14.0) | 16.1 (15.9) | 252.4 (229.3) | 47.7 (45.3) | 30.4 (29.0) | 47.4 (42.8) | 35.7 (32.9) | 28.5 (20.6) | 50.3 (44.9) | 19.1 (14.7) | 23.9 (22.4) | 16.2 (15.2) | 52.1 (45.2) | 290.0 (265.8) | 288.5 (248.4) |
| C (gcc -O2) | 34.7 (32.0) | 11.2 (10.5) | 15.3 (13.4) | 17.8 (16.8) | 17.0 (16.7) | 19.5 (16.5) | 47.2 (42.2) | 52.6 (50.3) | 85.5 (84.5) | 52.4 (50.1) | 36.7 (35.1) | 13.6 (12.8) | 13.2 (12.9) | 21.0 (20.1) | 25.6 (24.2) | 22.1 (20.7) | 39.3 (37.0) | 31.5 (30.2) | 18.1 (17.2) | 36.3 (33.4) | 15.6 (14.6) | 22.7 (21.2) | 16.9 (14.3) | 18.5 (15.2) | 191.4 (187.1) | 274.7 (238.9) |
| Rust (rustc -O) | 15.9 (14.6) | n/a | n/a | 13.6 (12.8) | 80.6 (79.1) | 20.5 (18.3) | n/a | n/a | n/a | n/a | 38.1 (37.7) | n/a | 14.5 (14.0) | 23.4 (21.4) | 28.8 (27.1) | 21.7 (18.8) | 52.6 (42.2) | 35.8 (31.1) | 20.8 (19.2) | 61.3 (59.0) | n/a | 23.1 (21.2) | 13.9 (13.5) | 20.9 (19.5) | 324.2 (274.6) | 312.4 (307.4) |
| Python 3 | 1188.6 (1122.1) | n/a | n/a | 383.7 (369.4) | 234.1 (223.8) | 316.7 (302.0) | n/a | n/a | n/a | n/a | 450.8 (401.7) | n/a | 509.0 (492.9) | 98.1 (95.0) | 134.4 (127.2) | 71.2 (61.4) | 285.8 (262.6) | 952.8 (862.5) | 147.1 (141.9) | 102.4 (97.6) | n/a | 283.0 (257.4) | 48.3 (46.9) | 181.2 (177.0) | 1419.9 (1287.9) | 863.2 (821.0) |
| Node.js | 197.7 (179.4) | n/a | n/a | 157.0 (143.1) | 165.7 (157.6) | 190.8 (166.2) | n/a | n/a | n/a | n/a | 131.1 (126.5) | n/a | 94.2 (90.4) | 105.3 (91.9) | 110.9 (102.0) | 104.3 (101.5) | 121.8 (117.2) | 114.7 (107.9) | 128.8 (118.3) | 124.5 (116.3) | n/a | 111.1 (107.8) | 97.9 (93.2) | 166.0 (162.8) | 808.6 (805.7) | 768.0 (677.4) |

## Peak memory (MiB, peak working set; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | map_ref_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 4.6 | 4.6 | 4.6 | 4.6 | 11.1 | 19.3 | 65.2 | 39.1 | 63.5 | 66.5 | 7.1 | 4.6 | 4.7 | 52.4 | 16.3 | 9.9 | 19.4 | 4.6 | 11.7 | 4.8 | 4.6 | 13.1 | 4.6 | 5.6 | 56.0 | 30.0 |
| C (gcc -O2) | 4.1 | 4.1 | 4.1 | 4.1 | 7.3 | 18.9 | 64.6 | 12.8 | 43.2 | 51.9 | 5.1 | 4.1 | 4.4 | 7.7 | 7.7 | 4.1 | 18.9 | 4.1 | 11.2 | 4.3 | 4.1 | 12.6 | 4.1 | 4.3 | 52.5 | 19.7 |
| Rust (rustc -O) | 4.2 | n/a | n/a | 4.2 | 7.4 | 19.0 | n/a | n/a | n/a | n/a | 5.2 | n/a | 4.3 | 7.8 | 7.7 | 4.2 | 19.0 | 4.2 | 11.3 | 4.4 | n/a | 12.7 | 4.2 | 4.8 | 55.0 | 19.8 |
| Python 3 | 11.0 | n/a | n/a | 11.0 | 73.7 | 142.7 | n/a | n/a | n/a | n/a | 20.4 | n/a | 13.6 | 21.0 | 21.1 | 16.8 | 26.2 | 11.1 | 49.3 | 11.4 | n/a | 54.2 | 11.0 | 26.2 | 113.5 | 38.1 |
| Node.js | 43.2 | n/a | n/a | 45.7 | 93.5 | 128.4 | n/a | n/a | n/a | n/a | 51.9 | n/a | 47.4 | 52.8 | 52.5 | 53.7 | 59.8 | 45.5 | 56.2 | 46.8 | n/a | 75.0 | 40.7 | 65.1 | 116.8 | 91.9 |

## Runtime by data scale (median (min), milliseconds; lower is better)

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| fib | small | 16.9 (15.0) | 13.4 (13.2) | 12.9 (12.4) | 47.0 (45.9) | 78.7 (73.6) |
| fib | medium | 33.0 (29.7) | 34.7 (32.0) | 15.9 (14.6) | 1188.6 (1122.1) | 197.7 (179.4) |
| fib | large | 45.4 (43.1) | 46.7 (43.1) | 16.9 (15.9) | 1733.6 (1727.0) | 252.9 (230.7) |
| fib_iter | small | 13.5 (12.9) | 11.6 (11.0) | n/a | n/a | n/a |
| fib_iter | medium | 15.7 (13.7) | 11.2 (10.5) | n/a | n/a | n/a |
| fib_iter | large | 14.2 (13.5) | 12.6 (12.1) | n/a | n/a | n/a |
| fib_memo | small | 11.2 (10.8) | 16.4 (16.3) | n/a | n/a | n/a |
| fib_memo | medium | 11.7 (11.0) | 15.3 (13.4) | n/a | n/a | n/a |
| fib_memo | large | 15.4 (15.3) | 15.2 (14.6) | n/a | n/a | n/a |
| loop_sum | small | 15.2 (15.1) | 15.6 (14.4) | 13.6 (13.1) | 88.1 (87.9) | 113.3 (95.2) |
| loop_sum | medium | 21.3 (18.1) | 17.8 (16.8) | 13.6 (12.8) | 383.7 (369.4) | 157.0 (143.1) |
| loop_sum | large | 24.9 (22.8) | 18.9 (18.0) | 14.7 (14.5) | 563.7 (551.9) | 191.0 (190.8) |
| string_build | small | 15.2 (14.6) | 19.7 (17.3) | 15.0 (14.9) | 53.0 (46.4) | 91.6 (86.8) |
| string_build | medium | 90.3 (83.5) | 17.0 (16.7) | 80.6 (79.1) | 234.1 (223.8) | 165.7 (157.6) |
| string_build | large | 296.3 (291.2) | 34.2 (31.1) | 295.5 (289.1) | 956.3 (946.6) | 432.2 (430.7) |
| sort_i64 | small | 15.1 (14.6) | 13.5 (12.9) | 14.7 (13.7) | 53.0 (51.8) | 91.7 (91.7) |
| sort_i64 | medium | 40.3 (39.4) | 36.7 (35.1) | 38.1 (37.7) | 450.8 (401.7) | 131.1 (126.5) |
| sort_i64 | large | 82.5 (81.9) | 73.0 (69.3) | 81.3 (75.2) | 1230.9 (1195.5) | 203.9 (196.3) |
| sort_insertion | small | 14.0 (13.3) | 13.9 (13.2) | n/a | n/a | n/a |
| sort_insertion | medium | 14.8 (14.0) | 13.6 (12.8) | n/a | n/a | n/a |
| sort_insertion | large | 17.9 (16.6) | 15.2 (14.4) | n/a | n/a | n/a |
| binary_trees | small | 24.0 (16.8) | 12.1 (11.7) | 11.6 (11.5) | 38.9 (38.0) | 94.6 (93.8) |
| binary_trees | medium | 252.4 (229.3) | 21.0 (20.1) | 23.4 (21.4) | 98.1 (95.0) | 105.3 (91.9) |
| binary_trees | large | 1034.4 (1027.3) | 53.5 (52.1) | 60.1 (59.2) | 324.9 (309.2) | 130.4 (128.9) |
| binary_trees_refs | small | 17.9 (17.5) | 14.2 (13.9) | 16.5 (16.2) | 62.9 (57.2) | 98.0 (97.5) |
| binary_trees_refs | medium | 47.7 (45.3) | 25.6 (24.2) | 28.8 (27.1) | 134.4 (127.2) | 110.9 (102.0) |
| binary_trees_refs | large | 148.8 (147.7) | 68.1 (66.5) | 73.9 (68.5) | 430.5 (423.3) | 140.2 (137.8) |
| string_split | small | 18.0 (17.2) | 17.8 (16.7) | 16.3 (16.0) | 45.5 (44.1) | 89.9 (84.8) |
| string_split | medium | 30.4 (29.0) | 22.1 (20.7) | 21.7 (18.8) | 71.2 (61.4) | 104.3 (101.5) |
| string_split | large | 168.6 (153.2) | 73.3 (65.1) | 64.2 (60.6) | 250.7 (244.3) | 273.8 (267.6) |
| sieve | small | 21.4 (19.6) | 14.4 (14.1) | 15.8 (15.2) | 48.0 (47.4) | 89.0 (87.6) |
| sieve | medium | 47.4 (42.8) | 39.3 (37.0) | 52.6 (42.2) | 285.8 (262.6) | 121.8 (117.2) |
| sieve | large | 131.6 (130.4) | 97.9 (94.9) | 111.0 (106.0) | 663.0 (651.5) | 184.3 (173.9) |
| hashmap_wordcount | small | 20.2 (18.0) | 14.8 (14.5) | 18.0 (17.3) | 45.2 (45.0) | 103.1 (99.0) |
| hashmap_wordcount | medium | 50.3 (44.9) | 36.3 (33.4) | 61.3 (59.0) | 102.4 (97.6) | 124.5 (116.3) |
| hashmap_wordcount | large | 138.6 (136.8) | 115.2 (112.9) | 251.9 (251.5) | 358.5 (335.9) | 219.4 (216.0) |
| array_wordcount | small | 15.7 (15.2) | 15.4 (15.2) | n/a | n/a | n/a |
| array_wordcount | medium | 19.1 (14.7) | 15.6 (14.6) | n/a | n/a | n/a |
| array_wordcount | large | 21.0 (19.3) | 16.6 (16.2) | n/a | n/a | n/a |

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
| modules_compile (compile-only) | 622,182 | 2,961,479 | n/a | n/a |
| package_compile (compile-only) | 307,261 | 762,308 | n/a | n/a |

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

