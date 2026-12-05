# lsaca cross-language benchmarks

Generated: 2026-12-05T22:51:46+08:00
Harness: python scripts/bench.py (see benchmarks/README.md)

## Environment

- OS: Windows-11-10.0.26300-SP0
- CPU: 12th Gen Intel(R) Core(TM) i7-1260P (16 logical CPUs)
- RAM: 15.63 GiB
- lsaca: lsaca 2.7.0 (target\bench-tools\lsaca.exe)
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

> lsaca cold build: the default `lsaca build -r`, repeated --compile-repeats times (default 3), each repeat starting from a fresh LSACA_CACHE_DIR. Since 1.2 the default build back end is the compiler's built-in direct C compiler back end: it emits the generated C and compiles it together with the cached runtime translation units using gcc. The cached build repeats the command against the same cache directory (the runtime objects and the content-addressed project are reused, so it mostly just re-links). The compiler still supports the older CMake + Ninja path via `lsaca build -r --cmake`; the harness does not measure it by default. Cold and cached compile times are medians of --compile-repeats runs (default 3); latest.json stores every run plus the minimum and maximum.

> compile_large, modules_compile, package_compile: compile-only workload(s). They measure how the lsaca build time scales with program size and project layout; they are not executed in the runtime or peak-memory tables.

> modules_compile is a multi-module program built from its crate root file, which loads the sibling module files; package_compile is a package with path dependencies built in package mode (no file argument; the manifest is discovered from the package directory).

## Runtime (median (min), milliseconds; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 38.3 (36.3) | 17.7 (16.9) | 22.1 (20.6) | 23.5 (20.8) | 116.3 (104.9) | 26.1 (24.9) | 54.5 (51.8) | 104.1 (90.5) | 80.7 (79.2) | 46.4 (44.1) | 20.1 (18.9) | 23.9 (22.9) | 295.8 (260.1) | 42.3 (40.4) | 41.0 (34.0) | 64.2 (55.2) | 50.9 (46.1) | 24.8 (23.6) | 54.8 (50.9) | 18.3 (17.8) | 21.4 (21.1) | 15.5 (14.8) | 49.3 (47.5) | 334.9 (302.7) | 248.9 (238.7) |
| C (gcc -O2) | 41.4 (39.7) | 18.6 (17.2) | 16.9 (14.3) | 17.2 (16.2) | 20.8 (19.3) | 19.8 (18.6) | 61.0 (54.8) | 70.2 (64.3) | 53.9 (52.5) | 44.3 (41.1) | 21.2 (16.3) | 20.7 (19.4) | 26.0 (25.7) | 26.4 (24.3) | 19.9 (19.4) | 65.3 (57.9) | 48.2 (44.4) | 20.2 (18.8) | 42.1 (39.8) | 15.2 (14.8) | 19.6 (18.6) | 13.7 (13.0) | 21.9 (19.7) | 245.1 (224.7) | 244.0 (231.9) |
| Rust (rustc -O) | 25.5 (22.7) | n/a | n/a | 22.8 (20.3) | 99.7 (88.9) | 21.0 (20.5) | n/a | n/a | n/a | 41.6 (39.1) | n/a | 21.7 (19.5) | 28.2 (27.4) | 30.0 (27.6) | 20.1 (19.4) | 51.6 (44.3) | 38.0 (37.1) | 17.4 (17.0) | 63.6 (59.7) | n/a | 20.6 (19.6) | 14.2 (13.9) | 19.2 (18.5) | 270.9 (250.7) | 362.7 (339.3) |
| Python 3 | 1389.5 (1373.8) | n/a | n/a | 486.4 (444.6) | 239.2 (235.0) | 316.5 (303.3) | n/a | n/a | n/a | 572.6 (498.0) | n/a | 663.7 (616.1) | 113.7 (108.8) | 114.8 (112.4) | 65.3 (60.6) | 313.0 (299.4) | 1062.7 (1024.4) | 150.0 (130.9) | 103.8 (98.2) | n/a | 311.9 (276.4) | 44.0 (41.2) | 184.5 (171.8) | 1569.0 (1429.0) | 794.5 (746.8) |
| Node.js | 230.6 (217.6) | n/a | n/a | 150.1 (144.4) | 158.1 (150.7) | 189.0 (187.8) | n/a | n/a | n/a | 169.7 (160.5) | n/a | 123.1 (121.5) | 123.0 (114.1) | 128.5 (108.8) | 123.6 (113.4) | 144.1 (136.6) | 154.6 (144.3) | 136.6 (128.3) | 145.5 (125.7) | n/a | 120.0 (113.5) | 92.1 (82.2) | 159.2 (153.3) | 886.4 (831.4) | 642.5 (588.5) |

## Peak memory (MiB, peak working set; lower is better)

| language | fib | fib_iter | fib_memo | loop_sum | string_build | vec_memory | vec_ref_views | line_views | compose_views | sort_i64 | sort_insertion | matrix_multiply | binary_trees | binary_trees_refs | string_split | sieve | mandelbrot | iterator_pipeline | hashmap_wordcount | array_wordcount | generic_stack | fn_pipeline | string_unicode | hashmap_i64 | hashmap_string |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| lsaca | 4.5 | 4.5 | 4.5 | 4.5 | 11.0 | 19.3 | 65.1 | 39.2 | 66.4 | 7.0 | 4.5 | 4.6 | 52.3 | 16.2 | 9.8 | 19.3 | 4.5 | 11.7 | 4.7 | 4.5 | 13.0 | 4.6 | 5.5 | 55.8 | 30.0 |
| C (gcc -O2) | 4.0 | 4.0 | 4.0 | 4.0 | 7.3 | 18.8 | 64.5 | 12.8 | 51.8 | 5.0 | 4.0 | 4.3 | 7.6 | 7.6 | 4.0 | 18.8 | 4.0 | 11.1 | 4.2 | 4.0 | 12.5 | 4.0 | 4.3 | 52.4 | 19.6 |
| Rust (rustc -O) | 4.1 | n/a | n/a | 4.1 | 7.3 | 18.9 | n/a | n/a | n/a | 5.2 | n/a | 4.2 | 7.7 | 7.7 | 4.3 | 18.9 | 4.1 | 11.2 | 4.4 | n/a | 12.6 | 4.1 | 4.7 | 55.8 | 19.7 |
| Python 3 | 10.9 | n/a | n/a | 10.9 | 74.4 | 142.7 | n/a | n/a | n/a | 20.2 | n/a | 13.5 | 21.0 | 21.0 | 17.0 | 26.2 | 10.9 | 49.2 | 11.3 | n/a | 54.1 | 11.0 | 25.9 | 113.5 | 38.0 |
| Node.js | 43.1 | n/a | n/a | 45.8 | 93.4 | 128.4 | n/a | n/a | n/a | 51.4 | n/a | 47.3 | 52.5 | 52.6 | 53.4 | 59.7 | 45.6 | 56.0 | 46.9 | n/a | 75.1 | 40.5 | 65.4 | 116.8 | 91.6 |

## Runtime by data scale (median (min), milliseconds; lower is better)

| program | scale | lsaca | C (gcc -O2) | Rust (rustc -O) | Python 3 | Node.js |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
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

## Independent oracles

> scripts/oracles.py reimplements every executed workload and recomputes its checksum line without running lsaca: 25 program checksums and 39 data-scale checksums agree with the expected output (mismatches: 0).

## Workloads

- fib: recursive fibonacci(30), called 10 times, checksummed; expected stdout checksum=8320400
- fib_iter: iterative fibonacci(30) with two rolling values, called 10 times; alternative implementation with the same checksum as fib; expected stdout checksum=8320400
- fib_memo: recursive fibonacci(30) with a memo table, called 10 times; alternative implementation with the same checksum as fib; expected stdout checksum=8320400
- loop_sum: integer sum 1..=8,000,000; expected stdout checksum=32000004000000
- string_build: append 1,000,000 numeric tokens (i % 1000) to a string; checksum is length,sum-of-token-values; expected stdout checksum=3890000,499500000
- vec_memory: build a vector of 1,000,000 Point{x=i64, y=i64}, then checksum; expected stdout checksum=1499998500000
- vec_ref_views: build a 4,000,000-element Vec<i64>, view every element through Vec<&i64> pushed from a borrowed iteration, sum by index and by iteration, then copy the last view out with pop; checksum is the indexed sum plus the last element, and the iterated sum; expected stdout checksum=8000001999999,7999998000000
- line_views: build 300,000 decimal lines as Vec<String>, index them through Vec<&String>, store the views in a struct with Option<&String> and Result<&String, i64> fields, then fold every line length; checksum is the total digit count, the line count and the first line length counted as an option and as a result; expected stdout checksum=1688890,300000,2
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

