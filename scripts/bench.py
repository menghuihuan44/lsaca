#!/usr/bin/env python3
"""Cross-language benchmark harness for the lsaca compiler.

Measures, for the same twelve workloads implemented in every language it
supports (lsaca, C, Rust, Python and Node.js; the compile_large workload is
lsaca-only and compile-only):

  * compile time  - lsaca cold build (one "lsaca build -r" with a fresh
                    content-addressed cache: emit C + compile the generated C
                    and the runtime translation units), lsaca cached build,
                    gcc -O2, rustc -O; interpreters are reported as n/a;
  * runtime       - one warm-up run plus N measured runs; median and min;
  * peak memory   - peak working set of the child process (Windows: psapi
                    GetProcessMemoryInfo polling; POSIX: /usr/bin/time or
                    /proc/<pid>/status VmHWM).

Every measured run is validated against the checksum the program is supposed to
print; the harness exits non-zero on any mismatch.

Usage (from the repository root):

    python scripts/bench.py                    # full suite
    python scripts/bench.py --quick            # fewer repetitions
    python scripts/bench.py --build-mode fallback
    python scripts/bench.py --programs fib,loop_sum --languages c,rust

Raw data is written to benchmarks/results/latest.json, markdown tables to
benchmarks/results/latest.md and stdout.  The harness is stdlib-only,
cross-platform and non-interactive.

lsaca build notes: since 1.2 a normal release build uses the compiler's default
built-in direct C compiler back end (generate C, invoke gcc on it; the runtime
translation units are cached under LSACA_CACHE_DIR).  This is what the
"lsaca cold build" and "lsaca cached build" columns measure.  The compiler
still ships the older CMake + Ninja path via the --cmake flag, but the harness
does not measure it by default.  If the default build cannot be driven in the
current environment, the harness falls back to "lsaca emit-c" plus a direct
gcc -O2 -DNDEBUG compile of the generated C and labels those numbers
accordingly; --build-mode fallback forces that path, --build-mode official (the
default build) disables the fallback.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]

# The independent reference implementations live next to this script.
_SCRIPTS_DIR = Path(__file__).resolve().parent
if str(_SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(_SCRIPTS_DIR))

import oracles  # noqa: E402  (sibling module; path configured above)

# ---------------------------------------------------------------------------
# Workloads
# ---------------------------------------------------------------------------

PROGRAMS = {
    "fib": {
        "expected": "checksum=8320400",
        "description": "recursive fibonacci(30), called 10 times, checksummed",
        "workload": {"n": 30, "repetitions": 10},
    },
    "fib_iter": {
        "expected": "checksum=8320400",
        "description": "iterative fibonacci(30) with two rolling values, called 10 times; "
                       "alternative implementation with the same checksum as fib",
        "workload": {"n": 30, "repetitions": 10, "algorithm": "iterative"},
        "languages": ["lsaca", "c"],
        "alternative": True,
    },
    "fib_memo": {
        "expected": "checksum=8320400",
        "description": "recursive fibonacci(30) with a memo table, called 10 times; "
                       "alternative implementation with the same checksum as fib",
        "workload": {"n": 30, "repetitions": 10, "algorithm": "memoised recursion"},
        "languages": ["lsaca", "c"],
        "alternative": True,
    },
    "loop_sum": {
        "expected": "checksum=32000004000000",
        "description": "integer sum 1..=8,000,000",
        "workload": {"n": 8000000},
    },
    "string_build": {
        "expected": "checksum=3890000,499500000",
        "description": "append 1,000,000 numeric tokens (i % 1000) to a string; "
                       "checksum is length,sum-of-token-values",
        "workload": {"tokens": 1000000, "delimiter": ","},
    },
    "vec_memory": {
        "expected": "checksum=1499998500000",
        "description": "build a vector of 1,000,000 Point{x=i64, y=i64}, then checksum",
        "workload": {"points": 1000000},
    },
    "vec_ref_views": {
        "expected": "checksum=8000001999999,7999998000000",
        "description": "build a 4,000,000-element Vec<i64>, view every element through "
                       "Vec<&i64> pushed from a borrowed iteration, sum by index and by "
                       "iteration, then copy the last view out with pop; checksum is the "
                       "indexed sum plus the last element, and the iterated sum",
        "workload": {"n": 4000000, "storage": "Vec<&i64> views"},
        "languages": ["lsaca", "c"],
    },
    "line_views": {
        "expected": "checksum=1688890,300000,2",
        "description": "build 300,000 decimal lines as Vec<String>, index them through "
                       "Vec<&String>, store the views in a struct with Option<&String> and "
                       "Result<&String, i64> fields, then fold every line length; checksum "
                       "is the total digit count, the line count and the first line length "
                       "counted as an option and as a result",
        "workload": {"n": 300000, "storage": "Vec<&String> and borrowed fields"},
        "languages": ["lsaca", "c"],
    },
    "map_ref_views": {
        "expected": "checksum=1499991500000,1499991500000",
        "description": "build a 1,000,000-element Vec<i64> and borrow every element through "
                       "a HashMap<i64, &i64> value, sum by keyed lookup and by iterating the "
                       "map values; checksum is the keyed sum and the iterated sum",
        "workload": {"n": 1000000, "storage": "HashMap<i64, &i64> values"},
        "languages": ["lsaca", "c"],
    },
    "compose_views": {
        "expected": "checksum=5999995000000,1999999000000,1999999000000,5,0",
        "description": "build a 2,000,000-element Vec<i64>, view it through Vec<Entry<'a>> "
                       "with a borrowed field, collect Vec<&i64> from the owned values, "
                       "call a closure that captures a reference, and sum a Vec<(&i64, i64)>; "
                       "checksum is the weighted entry sum, the collected sum, the closure "
                       "total, the tuple total and the first value",
        "workload": {"n": 2000000, "storage": "Vec<Entry<'a>>, collect, closure capture"},
        "languages": ["lsaca", "c"],
    },
    "sort_i64": {
        "expected": "checksum=21749,2147481261,214813518297651",
        "description": "sort 200,000 pseudo-random i64 values with an iterative quicksort "
                       "written in the language; checksum is first,last,sum",
        "workload": {"n": 200000, "algorithm": "iterative quicksort, middle pivot", "seed": 12345},
    },
    "sort_insertion": {
        "expected": "checksum=91125,2140623151,1054904362226",
        "description": "insertion sort over the same 1,000 pseudo-random i64 values as "
                       "sort_i64; alternative implementation for small inputs, checksum is "
                       "first,last,sum",
        "workload": {"n": 1000, "algorithm": "insertion sort", "seed": 12345},
        "languages": ["lsaca", "c"],
        "alternative": True,
    },
    "matrix_multiply": {
        "expected": "checksum=1018924712000",
        "description": "multiply two 160x160 i64 matrices with the naive triple loop; "
                       "checksum is the sum of the result entries",
        "workload": {"n": 160},
    },
    "binary_trees": {
        "expected": "checksum=2147450880",
        "description": "build a perfect binary tree of depth 16 (131,071 nodes) and sum "
                       "all payloads",
        "workload": {"depth": 16, "nodes": 131071},
    },
    "binary_trees_refs": {
        "expected": "checksum=2147450880",
        "description": "the same perfect binary tree of depth 16 (131,071 nodes) as "
                       "binary_trees, but summed through borrowed references "
                       "(&Option<Box<Node>>) instead of by value, so the traversal does "
                       "not copy the tree; checksum matches binary_trees",
        "workload": {"depth": 16, "nodes": 131071},
    },
    "string_split": {
        "expected": "checksum=194500,50000,24975000",
        "description": "build a 194,500-byte comma-separated numeric string, split it on "
                       "commas, parse every token and sum; checksum is len,count,sum",
        "workload": {"tokens": 50000, "delimiter": ","},
    },
    "sieve": {
        "expected": "checksum=148933",
        "description": "sieve of Eratosthenes: count the primes below 2,000,000",
        "workload": {"limit": 2000000},
    },
    "mandelbrot": {
        "expected": "checksum=6282265",
        "description": "600x400 Mandelbrot escape-time grid, at most 100 iterations per "
                       "pixel; checksum is the sum of iteration counts",
        "workload": {"width": 600, "height": 400, "max_iterations": 100},
    },
    "iterator_pipeline": {
        "expected": "checksum=166666166667000000",
        "description": "run 1,000,000 i64 values through the lazy chain "
                       "filter(even).map(x * x).fold(0, add) and print the folded sum; "
                       "measures iterator adapter overhead against a hand-written loop",
        "workload": {"values": 1000000, "pipeline": "iter().filter(even).map(x * x).fold(0, add)"},
    },
    "hashmap_wordcount": {
        "expected": "checksum=9766208,4096,49",
        "description": "count 200,000 deterministic words drawn from a 4,096-word alphabet in "
                       "a hash map, then fold the squared counts; checksum is the sum of "
                       "squared counts, the number of distinct keys and the highest frequency "
                       "(order-independent)",
        "workload": {"tokens": 200000, "alphabet": 4096, "key_type": "String",
                     "value_type": "i64"},
    },
    "array_wordcount": {
        "expected": "checksum=9766208,4096,49",
        "description": "count the same 200,000 deterministic words as hashmap_wordcount "
                       "in a flat indexed array of 4,096 counters instead of a hash map; "
                       "alternative implementation, same checksum",
        "workload": {"tokens": 200000, "alphabet": 4096, "storage": "flat indexed array"},
        "languages": ["lsaca", "c"],
        "alternative": True,
    },
    "generic_stack": {
        "expected": "checksum=499999500000,5900",
        "description": "the same generic stack instantiated for i64 and for String: push/pop "
                       "1,000,000 integers and 1,000 strings; checksum is integer sum and "
                       "total string byte length",
        "workload": {"integers": 1000000, "strings": 1000, "instantiations": ["i64", "String"]},
    },
    "fn_pipeline": {
        "expected": "checksum=53637,22",
        "description": "rule records that carry a label String and a fn(i64) -> i64 value in "
                       "one struct, applied 1,000 times each plus a clone of the first rule; "
                       "checksum is the result sum and total label byte length",
        "workload": {"rules": 3, "iterations": 1000, "clone_iterations": 500,
                     "fn_field": "fn(i64) -> i64", "non_copy_field": "String"},
    },
    "string_unicode": {
        "expected": "checksum=3357,6921,368454760",
        "description": "build a 120,000-scalar mixed ASCII/Unicode string one char at a time, "
                       "fold every scalar from iteration and from 1,000 random char_at "
                       "accesses, apply full-Unicode to_uppercase, slice on character "
                       "boundaries, push/pop and extend; checksum is char count, byte length "
                       "and the folded scalar checksum",
        "workload": {"chars": 120000, "alphabet": 24, "uppercase": "full Unicode"},
    },
    "hashmap_i64": {
        "expected": "checksum=821060469,900000,1000000",
        "description": "1,000,000 integer-key inserts, 1,000,000 present lookups, "
                       "1,000,000 absent lookups and 100,000 deletions in a hash map; "
                       "checksum is the folded value sum, the final length and the number "
                       "of successful lookups",
        "workload": {"inserts": 1000000, "present_lookups": 1000000,
                     "absent_lookups": 1000000, "deletes": 100000,
                     "key_type": "i64", "value_type": "i64"},
    },
    "hashmap_string": {
        "expected": "checksum=794025725,180000,200000",
        "description": "200,000 distinct generated String keys inserted into a hash map, then "
                       "200,000 present lookups, 200,000 absent lookups (folding the bytes of "
                       "each absent key) and 20,000 deletions; checksum is the folded value "
                       "sum, the final length and the number of successful lookups",
        "workload": {"tokens": 200000, "present_lookups": 200000,
                     "absent_lookups": 200000, "deletes": 20000,
                     "key_type": "String", "value_type": "i64"},
    },
    "compile_large": {
        "expected": "checksum=14655037",
        "description": "generated 4,511-line lsaca source (450 functions) used to measure "
                       "how the lsaca build time scales with program size",
        "workload": {"functions": 450, "lines": 4511},
        "languages": ["lsaca"],
        "compile_only": True,
    },
    "modules_compile": {
        "expected": "checksum=547598677",
        "description": "multi-module program: one crate root (main.ls) plus eight sibling "
                       "module files, about 3,600 lines in total, with structs, enums, "
                       "generics, trait impls, strings, vectors and hash maps; used to "
                       "measure the multi-file build path",
        "workload": {"modules": 8, "files": 9, "lines": 3587},
        "languages": ["lsaca"],
        "compile_only": True,
        "project": "benchmarks/programs/modules_compile",
        "project_kind": "modules",
    },
    "package_compile": {
        "expected": "checksum=417367897",
        "description": "package with path dependencies: the binary package compile_app plus "
                       "the library packages util_a and util_b (util_b depends on util_a), "
                       "about 1,090 lines spread over thirteen files, used to measure "
                       "package-mode builds",
        "workload": {"packages": 3, "module_files": 10, "files": 13, "lines": 1088},
        "languages": ["lsaca"],
        "compile_only": True,
        "project": "benchmarks/packages/compile_app",
        "project_kind": "package",
    },
}

# Attach the small/medium/large scale matrix to every workload that has one.
for _program, _spec in PROGRAMS.items():
    _scale_matrix = oracles.SCALES.get(_program)
    if _scale_matrix:
        _spec["scales"] = {name: dict(entry) for name, entry in _scale_matrix.items()}
del _program, _spec, _scale_matrix

LANGUAGES = ["lsaca", "c", "rust", "python", "node"]

SOURCE_EXT = {
    "lsaca": ".ls",
    "c": ".c",
    "rust": ".rs",
    "python": ".py",
    "node": ".js",
}

LANGUAGE_LABELS = {
    "lsaca": "lsaca",
    "c": "C (gcc -O2)",
    "rust": "Rust (rustc -O)",
    "python": "Python 3",
    "node": "Node.js",
}

# Languages that need a compiler toolchain; interpreters are reported as n/a.
COMPILED = ["lsaca", "c", "rust"]


# ---------------------------------------------------------------------------
# Small helpers
# ---------------------------------------------------------------------------


class HarnessError(RuntimeError):
    """Benchmark harness failure (bad toolchain, failed build, bad checksum)."""


def eprint(*args) -> None:
    print(*args, file=sys.stderr)


def now_iso() -> str:
    return datetime.now().astimezone().isoformat(timespec="seconds")


def rel_path(path, root: Path) -> str:
    try:
        return str(Path(path).resolve().relative_to(root))
    except ValueError:
        return str(path)


def sha256_file(path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def repository_commit(root: Path):
    """Best-effort short git commit for self-describing results (read-only)."""
    if not (root / ".git").exists():
        return None
    try:
        proc = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"],
            cwd=str(root),
            capture_output=True,
            text=True,
            timeout=10,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    if proc.returncode != 0:
        return None
    return (proc.stdout or "").strip() or None


def tail(text: str, limit: int = 1500) -> str:
    text = (text or "").strip()
    if len(text) <= limit:
        return text
    return "..." + text[-limit:]


def describe_failure(proc, limit: int = 1500) -> str:
    parts = []
    if proc.stdout and proc.stdout.strip():
        parts.append("stdout:\n" + tail(proc.stdout, limit))
    if proc.stderr and proc.stderr.strip():
        parts.append("stderr:\n" + tail(proc.stderr, limit))
    if not parts:
        return "(no output)"
    return "\n".join(parts)


def timed_run(cmd, env, cwd=None, timeout=600.0):
    """Run a command, return (CompletedProcess, wall_seconds)."""
    start = time.perf_counter()
    try:
        proc = subprocess.run(
            [str(part) for part in cmd],
            cwd=str(cwd) if cwd is not None else None,
            env=env,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
        )
    except subprocess.TimeoutExpired:
        raise HarnessError(
            "command timed out after %.0f s: %s" % (timeout, " ".join(str(p) for p in cmd))
        )
    except OSError as exc:
        raise HarnessError("could not run %s: %s" % (" ".join(str(p) for p in cmd), exc))
    return proc, time.perf_counter() - start


def capture_first_line(cmd, env, timeout=30.0):
    try:
        proc = subprocess.run(
            [str(part) for part in cmd],
            env=env,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
        )
    except (OSError, subprocess.TimeoutExpired):
        return None
    text = (proc.stdout or "").strip() or (proc.stderr or "").strip()
    if not text:
        return None
    return text.splitlines()[0].strip()


def capture_help(cmd, env, timeout=30.0):
    """Run a command and return its combined stdout/stderr (for CLI feature detection)."""
    try:
        proc = subprocess.run(
            [str(part) for part in cmd],
            env=env,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=timeout,
        )
    except (OSError, subprocess.TimeoutExpired):
        return ""
    return ((proc.stdout or "") + "\n" + (proc.stderr or "")).strip()


def lsaca_build_backend(help_text):
    """Derive (default build backend, --cmake availability) from 'lsaca help'.

    lsaca 1.2 defaults to a built-in direct C compiler back end and keeps the
    CMake + Ninja path behind --cmake; older compilers always used CMake.
    """
    text = help_text or ""
    cmake_flag = "--cmake" in text
    if cmake_flag and "direct C compiler back end" in text:
        return "direct C compiler back end (default; --cmake available)", True
    if cmake_flag:
        return "cmake (--cmake flag available)", True
    return "cmake (legacy, no --cmake flag)", False


# ---------------------------------------------------------------------------
# Environment / tool discovery
# ---------------------------------------------------------------------------


def known_tool_dirs():
    """Well-known install locations that are often missing from PATH."""
    if os.name != "nt":
        return []
    home = Path.home()
    return [
        Path(r"C:\msys64\ucrt64\bin"),
        Path(r"C:\msys64\mingw64\bin"),
        Path(r"C:\msys64\mingw32\bin"),
        Path(r"C:\Program Files\CMake\bin"),
        home / ".cargo" / "bin",
    ]


def build_child_env(root: Path):
    """Environment for every child process.

    - prepend well-known tool directories (MSYS2 gcc, CMake, cargo) to PATH so
      a plain "python scripts/bench.py" invocation works without a developer
      prompt;
    - point TEMP/TMP/TMPDIR inside the workspace: the DSH sandbox on this host
      blocks builds whose temp files land outside the workspace, and the lsaca
      driver also redirects the CMake/gcc environment itself;
    - drop LSACA_* overrides so measurements are deterministic.
    """
    env = dict(os.environ)
    seen = set()
    path_parts = []
    prepended = []
    for directory in known_tool_dirs():
        if directory.is_dir():
            key = str(directory).lower()
            if key not in seen:
                seen.add(key)
                path_parts.append(str(directory))
                prepended.append(str(directory))
    for part in env.get("PATH", "").split(os.pathsep):
        if part:
            key = part.lower()
            if key not in seen:
                seen.add(key)
                path_parts.append(part)
    env["PATH"] = os.pathsep.join(path_parts)
    tmp_dir = root / "target" / "bench-tmp" / "tmp"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    for var in ("TEMP", "TMP", "TMPDIR"):
        env[var] = str(tmp_dir)
    for var in ("LSACA_CACHE_DIR", "LSACA_CC", "LSACA_CFLAGS"):
        env.pop(var, None)
    env["PYTHONIOENCODING"] = "utf-8"
    return env, prepended, tmp_dir


def find_tool(name, env, extra_candidates=()):
    found = shutil.which(name, path=env.get("PATH", ""))
    if found:
        return found
    for candidate in extra_candidates:
        path = Path(candidate)
        if path.is_file():
            return str(path)
    return None


def detect_tools(env):
    home = Path.home()
    return {
        "gcc": find_tool(
            "gcc",
            env,
            [
                r"C:\msys64\ucrt64\bin\gcc.exe",
                r"C:\msys64\mingw64\bin\gcc.exe",
                r"C:\msys64\clang64\bin\gcc.exe",
            ],
        ),
        "rustc": find_tool("rustc", env, [home / ".cargo" / "bin" / "rustc.exe"]),
        "node": find_tool("node", env),
        "cmake": find_tool("cmake", env, [r"C:\Program Files\CMake\bin\cmake.exe"]),
        "ninja": find_tool("ninja", env, [r"C:\msys64\ucrt64\bin\ninja.exe"]),
        "python": sys.executable,
    }


def machine_info():
    info = {
        "platform": platform.platform(),
        "system": platform.system(),
        "release": platform.release(),
        "version": platform.version(),
        "machine": platform.machine(),
        "logical_cpus": os.cpu_count(),
        "cpu": platform.processor() or None,
        "ram_gib": None,
    }
    system = platform.system()
    if system == "Windows":
        try:
            import winreg

            key_path = r"HARDWARE\DESCRIPTION\System\CentralProcessor\0"
            with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, key_path) as key:
                info["cpu"] = str(winreg.QueryValueEx(key, "ProcessorNameString")[0]).strip()
        except OSError:
            pass
        try:
            import ctypes

            class MEMORYSTATUSEX(ctypes.Structure):
                _fields_ = [
                    ("dwLength", ctypes.c_ulong),
                    ("dwMemoryLoad", ctypes.c_ulong),
                    ("ullTotalPhys", ctypes.c_ulonglong),
                    ("ullAvailPhys", ctypes.c_ulonglong),
                    ("ullTotalPageFile", ctypes.c_ulonglong),
                    ("ullAvailPageFile", ctypes.c_ulonglong),
                    ("ullTotalVirtual", ctypes.c_ulonglong),
                    ("ullAvailVirtual", ctypes.c_ulonglong),
                    ("ullAvailExtendedVirtual", ctypes.c_ulonglong),
                ]

            status = MEMORYSTATUSEX()
            status.dwLength = ctypes.sizeof(MEMORYSTATUSEX)
            if ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
                info["ram_gib"] = round(status.ullTotalPhys / (1024**3), 2)
        except OSError:
            pass
    elif system == "Linux":
        try:
            for line in Path("/proc/cpuinfo").read_text(encoding="utf-8", errors="replace").splitlines():
                if line.lower().startswith("model name"):
                    info["cpu"] = line.split(":", 1)[1].strip()
                    break
        except OSError:
            pass
        try:
            for line in Path("/proc/meminfo").read_text(encoding="utf-8", errors="replace").splitlines():
                if line.startswith("MemTotal:"):
                    info["ram_gib"] = round(int(line.split()[1]) / (1024**2), 2)
                    break
        except (OSError, ValueError, IndexError):
            pass
    elif system == "Darwin":
        try:
            out = subprocess.run(
                ["sysctl", "-n", "machdep.cpu.brand_string"],
                capture_output=True,
                text=True,
                timeout=10,
            ).stdout.strip()
            if out:
                info["cpu"] = out
        except (OSError, subprocess.TimeoutExpired):
            pass
        try:
            out = subprocess.run(
                ["sysctl", "-n", "hw.memsize"], capture_output=True, text=True, timeout=10
            ).stdout.strip()
            if out:
                info["ram_gib"] = round(int(out) / (1024**3), 2)
        except (OSError, subprocess.TimeoutExpired, ValueError):
            pass
    if info["ram_gib"] is None:
        try:
            info["ram_gib"] = round(
                os.sysconf("SC_PAGE_SIZE") * os.sysconf("SC_PHYS_PAGES") / (1024**3), 2
            )
        except (ValueError, OSError, AttributeError):
            pass
    return info


# ---------------------------------------------------------------------------
# Peak memory measurement
# ---------------------------------------------------------------------------

PROCESS_QUERY_INFORMATION = 0x0400
PROCESS_VM_READ = 0x0010
PROCESS_QUERY_LIMITED_INFORMATION = 0x1000


def peak_memory_run(cmd, env, cwd):
    if os.name == "nt":
        return _windows_peak_memory(cmd, env, cwd)
    return _posix_peak_memory(cmd, env, cwd)


def _windows_peak_memory(cmd, env, cwd):
    import ctypes
    from ctypes import wintypes

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)

    class PROCESS_MEMORY_COUNTERS(ctypes.Structure):
        _fields_ = [
            ("cb", wintypes.DWORD),
            ("PageFaultCount", wintypes.DWORD),
            ("PeakWorkingSetSize", ctypes.c_size_t),
            ("WorkingSetSize", ctypes.c_size_t),
            ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPagedPoolUsage", ctypes.c_size_t),
            ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
            ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
            ("PagefileUsage", ctypes.c_size_t),
            ("PeakPagefileUsage", ctypes.c_size_t),
        ]

    psapi.GetProcessMemoryInfo.argtypes = [
        wintypes.HANDLE,
        ctypes.POINTER(PROCESS_MEMORY_COUNTERS),
        wintypes.DWORD,
    ]
    psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
    if hasattr(kernel32, "K32GetProcessMemoryInfo"):
        kernel32.K32GetProcessMemoryInfo.argtypes = psapi.GetProcessMemoryInfo.argtypes
        kernel32.K32GetProcessMemoryInfo.restype = wintypes.BOOL
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]

    def peak_of(handle):
        if not handle:
            return 0
        counters = PROCESS_MEMORY_COUNTERS()
        counters.cb = ctypes.sizeof(PROCESS_MEMORY_COUNTERS)
        ok = psapi.GetProcessMemoryInfo(
            wintypes.HANDLE(handle), ctypes.byref(counters), counters.cb
        )
        if not ok:
            try:
                ok = kernel32.K32GetProcessMemoryInfo(
                    wintypes.HANDLE(handle), ctypes.byref(counters), counters.cb
                )
            except AttributeError:
                ok = 0
        return int(counters.PeakWorkingSetSize) if ok else 0

    proc = subprocess.Popen(
        [str(part) for part in cmd],
        cwd=str(cwd) if cwd is not None else None,
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    handle = None
    deadline = time.perf_counter() + 0.5
    while time.perf_counter() < deadline:
        handle = kernel32.OpenProcess(
            PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, False, proc.pid
        )
        if not handle:
            handle = kernel32.OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, False, proc.pid)
        if handle:
            break
        if proc.poll() is not None:
            break
        time.sleep(0.001)
    peak = peak_of(handle)
    while proc.poll() is None:
        peak = max(peak, peak_of(handle))
        time.sleep(0.005)
    peak = max(peak, peak_of(handle))
    stdout, stderr = proc.communicate()
    if handle:
        kernel32.CloseHandle(handle)
    if peak > 0:
        return {
            "peak_bytes": peak,
            "method": "psapi GetProcessMemoryInfo PeakWorkingSetSize (polling)",
            "stdout": stdout,
            "stderr": stderr,
            "returncode": proc.returncode,
        }
    fallback = _powershell_peak_memory(cmd, env, cwd)
    fallback.setdefault("method", "PowerShell Process.PeakWorkingSet64 (polling)")
    return fallback


def _ps_quote(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def _powershell_peak_memory(cmd, env, cwd):
    tmp_root = Path(env.get("TEMP") or (Path.cwd() / "target" / "bench-tmp" / "tmp"))
    tmp_root.mkdir(parents=True, exist_ok=True)
    token = "%d-%d" % (os.getpid(), time.time_ns())
    out_file = tmp_root / ("ps-mem-out-%s.txt" % token)
    err_file = tmp_root / ("ps-mem-err-%s.txt" % token)
    arguments = " ".join(_ps_quote(str(part)) for part in cmd[1:])
    script = r"""
$ErrorActionPreference = 'Stop'
$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = %s
$psi.Arguments = %s
$psi.WorkingDirectory = %s
$psi.UseShellExecute = $false
$psi.RedirectStandardOutput = $true
$psi.RedirectStandardError = $true
$p = New-Object System.Diagnostics.Process
$p.StartInfo = $psi
$null = $p.Start()
$peak = 0
while (-not $p.HasExited) {
    try { $p.Refresh(); if ($p.PeakWorkingSet64 -gt $peak) { $peak = $p.PeakWorkingSet64 } } catch { }
    Start-Sleep -Milliseconds 5
}
$p.WaitForExit()
$out = $p.StandardOutput.ReadToEnd()
$err = $p.StandardError.ReadToEnd()
[System.IO.File]::WriteAllText(%s, $out)
[System.IO.File]::WriteAllText(%s, $err)
Write-Output ("PEAK=" + $peak)
Write-Output ("EXIT=" + $p.ExitCode)
""" % (
        _ps_quote(str(cmd[0])),
        _ps_quote(arguments),
        _ps_quote(str(cwd) if cwd is not None else os.getcwd()),
        _ps_quote(str(out_file)),
        _ps_quote(str(err_file)),
    )
    try:
        proc = subprocess.run(
            ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script],
            env=env,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
            timeout=300,
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return {
            "peak_bytes": None,
            "method": "unavailable",
            "note": "psapi and PowerShell memory sampling both failed: %s" % exc,
            "stdout": "",
            "stderr": "",
            "returncode": None,
        }
    peak = 0
    exit_code = None
    for line in (proc.stdout or "").splitlines():
        if line.startswith("PEAK="):
            try:
                peak = int(line[len("PEAK="):].strip())
            except ValueError:
                peak = 0
        elif line.startswith("EXIT="):
            try:
                exit_code = int(line[len("EXIT="):].strip())
            except ValueError:
                exit_code = None
    stdout = out_file.read_text(encoding="utf-8", errors="replace") if out_file.is_file() else ""
    stderr = err_file.read_text(encoding="utf-8", errors="replace") if err_file.is_file() else ""
    for path in (out_file, err_file):
        try:
            path.unlink()
        except OSError:
            pass
    return {
        "peak_bytes": peak or None,
        "method": "PowerShell Process.PeakWorkingSet64 (polling)",
        "stdout": stdout,
        "stderr": stderr,
        "returncode": exit_code,
    }


def _posix_peak_memory(cmd, env, cwd):
    # Preferred: /usr/bin/time, which reports the true peak RSS in one run.
    time_bin = Path("/usr/bin/time")
    if time_bin.is_file():
        if platform.system() == "Linux":
            argv = [str(time_bin), "-v"] + [str(part) for part in cmd]
            pattern = re.compile(r"^\s*Maximum resident set size \(kbytes\):\s*(\d+)", re.M)
            multiplier = 1024
            method = "/usr/bin/time -v (Maximum resident set size)"
        else:
            argv = [str(time_bin), "-l"] + [str(part) for part in cmd]
            pattern = re.compile(r"^\s*(\d+)\s+maximum resident set size", re.M)
            multiplier = 1
            method = "/usr/bin/time -l (maximum resident set size)"
        try:
            proc = subprocess.run(
                argv,
                cwd=str(cwd) if cwd is not None else None,
                env=env,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=300,
            )
        except (OSError, subprocess.TimeoutExpired):
            proc = None
        if proc is not None:
            match = pattern.search(proc.stderr or "")
            if match:
                return {
                    "peak_bytes": int(match.group(1)) * multiplier,
                    "method": method,
                    "stdout": proc.stdout,
                    "stderr": proc.stderr,
                    "returncode": proc.returncode,
                }
    # Fallback: poll VmHWM from /proc (Linux only).
    if Path("/proc").is_dir():
        proc = subprocess.Popen(
            [str(part) for part in cmd],
            cwd=str(cwd) if cwd is not None else None,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        status_path = Path("/proc") / str(proc.pid) / "status"
        peak_kib = 0
        vhwm = re.compile(r"^VmHWM:\s*(\d+)\s*kB", re.M)
        while proc.poll() is None:
            try:
                match = vhwm.search(status_path.read_text(encoding="utf-8", errors="replace"))
                if match:
                    peak_kib = max(peak_kib, int(match.group(1)))
            except OSError:
                pass
            time.sleep(0.002)
        stdout, stderr = proc.communicate()
        if peak_kib:
            return {
                "peak_bytes": peak_kib * 1024,
                "method": "/proc/<pid>/status VmHWM (polling)",
                "stdout": stdout,
                "stderr": stderr,
                "returncode": proc.returncode,
            }
        return {
            "peak_bytes": None,
            "method": "unavailable",
            "note": "could not sample VmHWM (process too short-lived?)",
            "stdout": stdout,
            "stderr": stderr,
            "returncode": proc.returncode,
        }
    return {
        "peak_bytes": None,
        "method": "unavailable",
        "note": "no /usr/bin/time and no /proc on this platform",
        "stdout": "",
        "stderr": "",
        "returncode": None,
    }



# ---------------------------------------------------------------------------
# Harness
# ---------------------------------------------------------------------------


def summarize_runs(times):
    """Distribution summary for a list of measured run times (seconds)."""
    if not times:
        return {
            "mean_s": None,
            "stdev_s": None,
            "ci95_s": None,
            "outliers_s": [],
            "outlier_count": 0,
        }
    values = [float(value) for value in times]
    mean = statistics.fmean(values)
    stdev = statistics.stdev(values) if len(values) > 1 else 0.0
    median = statistics.median(values)
    mad = statistics.median([abs(value - median) for value in values])
    if mad > 0.0:
        outliers = [value for value in values if abs(value - median) > 3.0 * mad]
    else:
        outliers = []
    ci95 = 1.96 * stdev / math.sqrt(len(values)) if len(values) > 1 else 0.0
    return {
        "mean_s": round(mean, 6),
        "stdev_s": round(stdev, 6),
        "ci95_s": round(ci95, 6),
        "outliers_s": [round(value, 6) for value in outliers],
        "outlier_count": len(outliers),
    }


class Harness:
    def __init__(self, args):
        self.args = args
        self.root = Path(args.root).resolve()
        self.programs_dir = self.root / "benchmarks" / "programs"
        if not self.programs_dir.is_dir():
            raise HarnessError(
                "benchmark programs not found at %s (run from the repository root)"
                % self.programs_dir
            )
        self.results_dir = self.root / "benchmarks" / "results"
        self.results_dir.mkdir(parents=True, exist_ok=True)
        self.tmp_root = self.root / "target" / "bench-tmp"
        self.tmp_root.mkdir(parents=True, exist_ok=True)
        self.env, self.path_prepend, self.tmp_dir = build_child_env(self.root)
        self.tools = detect_tools(self.env)
        self.warnings = []
        self.lsaca_mode = None  # None (not tried yet) / "official" / "fallback"
        self.official_attempt_error = None
        self.compiler = None
        self.lsaca_version = None
        self.lsaca_help = ""
        self.default_backend = "unknown"
        self.cmake_flag = False
        self.programs = (
            [p for p in PROGRAMS if p in args.programs] if args.programs else list(PROGRAMS)
        )
        self.languages = (
            [l for l in LANGUAGES if l in args.languages] if args.languages else list(LANGUAGES)
        )
        self.scale_names = [
            name for name in oracles.SCALE_NAMES if not args.scales or name in args.scales
        ]
        self.scale_runs = max(1, args.scale_runs)
        if args.quick:
            self.scale_runs = min(self.scale_runs, 2)
        # Fresh scratch area for this run (build outputs, caches).
        shutil.rmtree(self.tmp_root / "build", ignore_errors=True)
        shutil.rmtree(self.tmp_root / "cache", ignore_errors=True)

    # -- setup ------------------------------------------------------------

    def ensure_compiler(self):
        target_dir = self.root / "target" / "bench-tools"
        target_dir.mkdir(parents=True, exist_ok=True)
        dest = target_dir / ("lsaca.exe" if os.name == "nt" else "lsaca")
        if self.args.compiler:
            src = Path(self.args.compiler).resolve()
        else:
            src = self.root / "target" / "release" / ("lsaca.exe" if os.name == "nt" else "lsaca")
        if not src.is_file():
            if dest.is_file():
                self.warnings.append(
                    "%s is missing; reusing the previously copied compiler at %s"
                    % (rel_path(src, self.root), rel_path(dest, self.root))
                )
                src = dest
            else:
                raise HarnessError(
                    "lsaca compiler not found. Build it first: cargo build --release -p lsaca-cli. "
                    "Expected target/release/lsaca.exe"
                )
        if src.resolve() != dest.resolve():
            shutil.copy2(src, dest)
        self.compiler = dest
        version = capture_first_line([dest, "version"], self.env)
        if not version or "lsaca" not in version.lower():
            raise HarnessError(
                "the copied compiler at %s did not answer 'version' correctly (got %r)"
                % (rel_path(dest, self.root), version)
            )
        self.lsaca_version = version
        self.lsaca_help = capture_help([dest, "help"], self.env)
        self.default_backend, self.cmake_flag = lsaca_build_backend(self.lsaca_help)

    def toolchain_info(self):
        info = {
            "lsaca": self.lsaca_version,
            "lsaca_compiler": rel_path(self.compiler, self.root) if self.compiler else None,
            "python": "Python " + platform.python_version(),
        }
        info["lsaca_build_backend"] = self.default_backend
        info["lsaca_cmake_flag"] = self.cmake_flag
        if self.compiler is not None:
            info["lsaca_compiler_sha256"] = sha256_file(self.compiler)[:16]
            info["lsaca_compiler_mtime"] = (
                datetime.fromtimestamp(self.compiler.stat().st_mtime)
                .astimezone()
                .isoformat(timespec="seconds")
            )
        commit = repository_commit(self.root)
        if commit:
            info["repository_commit"] = commit
        if self.tools["gcc"]:
            info["gcc"] = capture_first_line([self.tools["gcc"], "--version"], self.env)
        if self.tools["rustc"]:
            info["rustc"] = capture_first_line([self.tools["rustc"], "--version"], self.env)
        if self.tools["node"]:
            info["node"] = capture_first_line([self.tools["node"], "--version"], self.env)
        if self.tools["cmake"]:
            info["cmake"] = capture_first_line([self.tools["cmake"], "--version"], self.env)
        if self.tools["ninja"]:
            info["ninja"] = capture_first_line([self.tools["ninja"], "--version"], self.env)
        return info

    def available(self, language):
        if language == "lsaca":
            return self.compiler is not None
        if language == "c":
            return bool(self.tools["gcc"])
        if language == "rust":
            return bool(self.tools["rustc"])
        if language == "python":
            return bool(self.tools["python"])
        if language == "node":
            return bool(self.tools["node"])
        return False

    def unavailable_reason(self, language):
        if language == "lsaca":
            return "lsaca compiler not available"
        if language == "c":
            return "gcc not found on PATH"
        if language == "rust":
            return "rustc not found on PATH (cargo bin is normally added automatically)"
        if language == "node":
            return "node not found on PATH"
        return "tool not found"

    # -- paths ------------------------------------------------------------

    def src_path(self, program, language):
        return self.programs_dir / (program + SOURCE_EXT[language])

    def fresh_cache_dir(self, label):
        path = self.tmp_root / "cache" / ("%s-%d-%d" % (label, os.getpid(), time.time_ns()))
        path.mkdir(parents=True, exist_ok=False)
        return path

    def build_dir(self, program, language):
        path = self.tmp_root / "build" / program / language
        path.mkdir(parents=True, exist_ok=True)
        return path

    def find_built_exe(self, outdir, program):
        expected = program + (".exe" if os.name == "nt" else "")
        candidate = outdir / expected
        if candidate.is_file():
            return candidate
        for path in sorted(outdir.iterdir()):
            if path.is_file() and path.suffix.lower() == ".exe":
                return path
            if (
                os.name != "nt"
                and path.is_file()
                and not path.suffix
                and os.access(path, os.X_OK)
            ):
                return path
        return None

    # -- builds -----------------------------------------------------------

    def build_lsaca(self, program, src, outdir):
        return self._build_with_fallback(
            program,
            lambda: self.build_lsaca_official(program, src, outdir),
            lambda: self.build_lsaca_fallback(program, src, outdir),
        )

    def _build_with_fallback(self, program, official_builder, fallback_builder):
        """Run the default lsaca build, falling back to emit-c + gcc when needed.

        The official builder performs one default 'lsaca build' (cold plus the
        cached repeats) and returns its record; the fallback builder performs the
        emit-c + direct gcc path.  Both file-based and project (multi-file or
        package) workloads share this switching logic so they record the same
        build modes and warnings.
        """
        if self.args.build_mode == "fallback":
            record = fallback_builder()
            record["mode"] = "fallback"
            self.lsaca_mode = "fallback"
            return record
        if self.lsaca_mode != "fallback":
            try:
                record = official_builder()
                record["mode"] = "official"
                self.lsaca_mode = "official"
                return record
            except HarnessError as exc:
                self.official_attempt_error = str(exc)
                if self.args.build_mode == "official":
                    raise
                self.lsaca_mode = "fallback"
                first_line = str(exc).splitlines()[0]
                self.warnings.append(
                    "the default lsaca build (direct C compiler back end) failed or timed out; "
                    "falling back to lsaca emit-c + gcc for every program. Reason: " + first_line
                )
                eprint("[bench] NOTE: default lsaca build failed, using emit-c + gcc fallback")
                eprint("[bench]       " + first_line)
                record = fallback_builder()
                record["mode"] = "fallback"
                record["official_attempt_error"] = tail(str(exc), 2000)
                return record
        record = fallback_builder()
        record["mode"] = "fallback"
        return record

    # -- project builds (multi-file and package workloads) -----------------

    def project_dir(self, spec):
        return self.root / spec["project"]

    def project_entry_point(self, spec):
        """Return the source file a project workload builds from.

        Multi-module projects are built by passing their crate root file to the
        compiler (standalone file mode); packages are built in package mode from
        the package directory, so their entry point is only used for reporting.
        """
        project = self.project_dir(spec)
        if spec["project_kind"] == "package":
            return project / "src" / "main.ls"
        return project / "main.ls"

    def package_name(self, project):
        """Best-effort read of the name field from a package manifest."""
        manifest = project / "lsaca.toml"
        if not manifest.is_file():
            return None
        try:
            text = manifest.read_text(encoding="utf-8")
        except OSError:
            return None
        match = re.search(r'^\s*name\s*=\s*"([^"]+)"\s*$', text, re.MULTILINE)
        return match.group(1) if match else None

    def project_build_command(self, spec, outdir):
        """Return (argv, cwd) for one default 'lsaca build -r' of a project.

        Multi-module projects pass their crate root file explicitly so module
        files are discovered relative to it; packages run in package mode (no
        file argument) from the package directory that contains lsaca.toml.
        """
        project = self.project_dir(spec)
        if spec["project_kind"] == "package":
            return [self.compiler, "build", "-r", "-o", str(outdir)], project
        root = self.project_entry_point(spec)
        return [self.compiler, "build", "-r", str(root), "-o", str(outdir)], self.root

    def project_fallback_emit_args(self, spec):
        project = self.project_dir(spec)
        if spec["project_kind"] == "package":
            return ["emit-c", "-r"], project
        return ["emit-c", "-r", str(self.project_entry_point(spec))], self.root

    def find_project_exe(self, program, spec, outdir):
        if spec["project_kind"] == "package":
            name = self.package_name(self.project_dir(spec))
            if name:
                candidate = outdir / (name + (".exe" if os.name == "nt" else ""))
                if candidate.is_file():
                    return candidate
        else:
            candidate = outdir / ("main" + (".exe" if os.name == "nt" else ""))
            if candidate.is_file():
                return candidate
        return self.find_built_exe(outdir, program)

    def build_project(self, program, spec, outdir):
        project = self.project_dir(spec)
        if not project.is_dir():
            raise HarnessError(
                "missing benchmark project for %s: %s"
                % (program, rel_path(project, self.root))
            )
        return self._build_with_fallback(
            program,
            lambda: self.build_project_official(program, spec, outdir),
            lambda: self.build_project_fallback(program, spec, outdir),
        )

    def build_project_official(self, program, spec, outdir):
        outdir.mkdir(parents=True, exist_ok=True)
        cmd, cwd = self.project_build_command(spec, outdir)
        # A cold build starts from an empty LSACA_CACHE_DIR, so every repeat
        # pays the full pipeline (emit the C project, compile it and the
        # runtime, link). Repeat it to report a median and a spread.
        cold = []
        cache = None
        for repeat in range(self.compile_repeats):
            cache = self.fresh_cache_dir(
                "%s-official-cold-%d" % (program, repeat + 1)
            )
            env = dict(self.env)
            env["LSACA_CACHE_DIR"] = str(cache)
            proc, cold_s = timed_run(cmd, env, cwd=cwd, timeout=self.args.official_timeout)
            if proc.returncode != 0:
                raise HarnessError(
                    "official lsaca build failed for %s (exit %s):\n%s"
                    % (program, proc.returncode, describe_failure(proc))
                )
            cold.append(round(cold_s, 6))
        env = dict(self.env)
        env["LSACA_CACHE_DIR"] = str(cache)
        exe = self.find_project_exe(program, spec, outdir)
        if exe is None:
            raise HarnessError(
                "official lsaca build reported success but no executable was found in %s"
                % rel_path(outdir, self.root)
            )
        cached = []
        for _ in range(self.compile_repeats):
            proc_cached, cached_s = timed_run(
                cmd, env, cwd=cwd, timeout=self.args.official_timeout
            )
            if proc_cached.returncode != 0:
                raise HarnessError(
                    "cached lsaca build failed for %s (exit %s):\n%s"
                    % (program, proc_cached.returncode, describe_failure(proc_cached))
                )
            cached.append(round(cached_s, 6))
        # Sum every generated C file of the project (a multi-module or package
        # build emits one or more translation units per source file).
        generated_files = sorted(
            (path for path in cache.rglob("*.c") if path.is_file()),
            key=lambda path: str(path),
        )
        generated_c_bytes = (
            sum(path.stat().st_size for path in generated_files) if generated_files else None
        )
        layout = (
            "package mode: 'lsaca build -r' with no file argument from the package "
            "directory (the manifest is discovered upward and path dependencies are built)"
            if spec["project_kind"] == "package"
            else "multi-file mode: 'lsaca build -r <crate root>' where the root file's "
            "'mod' declarations load the sibling module files"
        )
        return {
            "kind": "lsaca-official",
            "backend": self.default_backend,
            "cold_runs_s": cold,
            "cold_s": round(statistics.median(cold), 6),
            "cold_median_s": round(statistics.median(cold), 6),
            "cold_min_s": round(min(cold), 6),
            "cold_max_s": round(max(cold), 6),
            "cached_runs_s": cached,
            "cached_median_s": round(statistics.median(cached), 6) if cached else None,
            "cached_min_s": round(min(cached), 6) if cached else None,
            "cached_max_s": round(max(cached), 6) if cached else None,
            "generated_c_bytes": generated_c_bytes,
            "generated_c_files": len(generated_files) or None,
            "exe": rel_path(exe, self.root),
            "note": "cold build runs the default 'lsaca build -r' once per "
                    "compile_repeats repeat, each time with a fresh "
                    "LSACA_CACHE_DIR (%s); the cached build re-uses the same cache "
                    "directory and only re-links the executable" % layout,
        }

    def build_project_fallback(self, program, spec, outdir):
        emit_args, cwd = self.project_fallback_emit_args(spec)
        return self._fallback_build(program, outdir, emit_args, cwd)

    def build_lsaca_official(self, program, src, outdir):
        outdir.mkdir(parents=True, exist_ok=True)
        cmd = [self.compiler, "build", "-r", str(src), "-o", str(outdir)]
        # Cold repeats each start from an empty LSACA_CACHE_DIR so the recorded
        # spread covers the full emit/compile/link pipeline.
        cold = []
        cache = None
        for repeat in range(self.compile_repeats):
            cache = self.fresh_cache_dir(
                "%s-official-cold-%d" % (program, repeat + 1)
            )
            env = dict(self.env)
            env["LSACA_CACHE_DIR"] = str(cache)
            proc, cold_s = timed_run(cmd, env, cwd=self.root, timeout=self.args.official_timeout)
            if proc.returncode != 0:
                raise HarnessError(
                    "official lsaca build failed for %s (exit %s):\n%s"
                    % (program, proc.returncode, describe_failure(proc))
                )
            cold.append(round(cold_s, 6))
        env = dict(self.env)
        env["LSACA_CACHE_DIR"] = str(cache)
        exe = self.find_built_exe(outdir, program)
        if exe is None:
            raise HarnessError(
                "official lsaca build reported success but no executable was found in %s"
                % rel_path(outdir, self.root)
            )
        cached = []
        for _ in range(self.compile_repeats):
            proc_cached, cached_s = timed_run(
                cmd, env, cwd=self.root, timeout=self.args.official_timeout
            )
            if proc_cached.returncode != 0:
                raise HarnessError(
                    "cached lsaca build failed for %s (exit %s):\n%s"
                    % (program, proc_cached.returncode, describe_failure(proc_cached))
                )
            cached.append(round(cached_s, 6))
        # Size of the program-specific generated C (useful context for the
        # compile-time numbers; the runtime translation units are shared).
        main_c = next((path for path in cache.rglob("main.c") if path.is_file()), None)
        generated_c_bytes = main_c.stat().st_size if main_c else None
        return {
            "kind": "lsaca-official",
            "backend": self.default_backend,
            "cold_runs_s": cold,
            "cold_s": round(statistics.median(cold), 6),
            "cold_median_s": round(statistics.median(cold), 6),
            "cold_min_s": round(min(cold), 6),
            "cold_max_s": round(max(cold), 6),
            "cached_runs_s": cached,
            "cached_median_s": round(statistics.median(cached), 6) if cached else None,
            "cached_min_s": round(min(cached), 6) if cached else None,
            "cached_max_s": round(max(cached), 6) if cached else None,
            "generated_c_bytes": generated_c_bytes,
            "exe": rel_path(exe, self.root),
            "note": "cold build runs the default 'lsaca build -r' once per "
                    "compile_repeats repeat, each time with a fresh "
                    "LSACA_CACHE_DIR (emit the generated C, compile it and the cached runtime "
                    "translation units with gcc); the cached build re-uses the same cache "
                    "directory and only re-links the executable",
        }

    def build_lsaca_fallback(self, program, src, outdir):
        return self._fallback_build(
            program, outdir, ["emit-c", "-r", str(src)], self.root
        )

    def _fallback_build(self, program, outdir, emit_args, cwd):
        """lsaca emit-c (release) plus a direct gcc -O2 -DNDEBUG compile."""
        gen = outdir / "generated"
        outdir.mkdir(parents=True, exist_ok=True)
        env = dict(self.env)
        env["LSACA_CACHE_DIR"] = str(self.fresh_cache_dir(program + "-emit"))
        emit_runs = []
        for _ in range(self.compile_repeats):
            shutil.rmtree(gen, ignore_errors=True)
            proc, emit_s = timed_run(
                [self.compiler] + list(emit_args) + ["-o", str(gen)],
                env,
                cwd=cwd,
                timeout=120,
            )
            if proc.returncode != 0:
                raise HarnessError(
                    "lsaca emit-c failed for %s:\n%s" % (program, describe_failure(proc))
                )
            emit_runs.append(round(emit_s, 6))
        required = ("main.c", "lsaca_rt.h", "lsaca_rt.c")
        for name in required:
            if not (gen / name).is_file():
                raise HarnessError(
                    "lsaca emit-c did not produce %s in %s" % (name, rel_path(gen, self.root))
                )
        # Since 1.2 the runtime is split into several translation units
        # (lsaca_rt.c plus optional lsaca_rt_string.c / _vec.c / _fmt.c), so
        # compile every generated .c file rather than a fixed pair.
        generated_c = sorted(gen.glob("*.c"), key=lambda path: path.name)
        if not generated_c:
            raise HarnessError(
                "lsaca emit-c produced no .c files in %s" % rel_path(gen, self.root)
            )
        exe = outdir / ("lsaca_" + program + (".exe" if os.name == "nt" else ""))
        if not self.tools["gcc"]:
            raise HarnessError("gcc is required for the lsaca fallback build path")
        gcc_runs = []
        for _ in range(self.compile_repeats):
            if exe.exists():
                exe.unlink()
            cmd = [self.tools["gcc"], "-O2", "-DNDEBUG"]
            cmd.extend(str(path) for path in generated_c)
            # The generated C uses the platform math library everywhere and the
            # v2.1 runtime's net/io translation unit needs the Winsock/crypto
            # libraries on Windows. The default `lsaca build` path adds these
            # itself; the fallback has to mirror that so it can link.
            cmd.append("-lm")
            if os.name == "nt":
                cmd.extend(["-lws2_32", "-lbcrypt"])
            cmd.extend(["-o", str(exe)])
            proc, gcc_s = timed_run(cmd, env, cwd=gen, timeout=300)
            if proc.returncode != 0:
                raise HarnessError(
                    "gcc failed to compile the C generated by lsaca for %s:\n%s"
                    % (program, describe_failure(proc))
                )
            gcc_runs.append(round(gcc_s, 6))
        return {
            "kind": "lsaca-fallback",
            "emit_c_runs_s": emit_runs,
            "gcc_runs_s": gcc_runs,
            "emit_c_median_s": round(statistics.median(emit_runs), 6),
            "emit_c_min_s": round(min(emit_runs), 6),
            "emit_c_max_s": round(max(emit_runs), 6),
            "gcc_median_s": round(statistics.median(gcc_runs), 6),
            "gcc_min_s": round(min(gcc_runs), 6),
            "gcc_max_s": round(max(gcc_runs), 6),
            "total_s": round(statistics.median(emit_runs) + statistics.median(gcc_runs), 6),
            "generated_c_bytes": sum(path.stat().st_size for path in generated_c),
            "generated_c_files": len(generated_c),
            "exe": rel_path(exe, self.root),
            "note": "fallback: lsaca emit-c -r (release: wrapping arithmetic, same "
                    "optimizations as the default build) plus a direct gcc -O2 -DNDEBUG compile "
                    "of the generated C (the default 'lsaca build' path could not be driven in "
                    "this environment)",
        }

    def build_native(self, language, program, src, outdir):
        exe = outdir / (program + "_" + language + (".exe" if os.name == "nt" else ""))
        if language == "c":
            cmd = [self.tools["gcc"], "-O2", str(src), "-o", str(exe)]
        elif language == "rust":
            cmd = [self.tools["rustc"], "-O", str(src), "-o", str(exe)]
        else:
            raise HarnessError("build_native called for %r" % language)
        runs = []
        for _ in range(self.compile_repeats):
            if exe.exists():
                exe.unlink()
            proc, compile_s = timed_run(cmd, self.env, cwd=outdir, timeout=300)
            if proc.returncode != 0:
                raise HarnessError(
                    "%s compile failed for %s:\n%s"
                    % (language, program, describe_failure(proc))
                )
            runs.append(round(compile_s, 6))
        return {
            "kind": "native",
            "runs_s": runs,
            "median_s": round(statistics.median(runs), 6),
            "min_s": round(min(runs), 6),
            "max_s": round(max(runs), 6),
            "exe": rel_path(exe, self.root),
            "command": " ".join(str(part) for part in cmd),
        }

    # -- execution --------------------------------------------------------

    def program_command(self, language, program, exe_rel):
        if language == "python":
            return [self.tools["python"], str(self.src_path(program, language))]
        if language == "node":
            return [self.tools["node"], str(self.src_path(program, language))]
        return [str(self.root / exe_rel)]

    def validate_output(self, proc, expected, language, program, phase):
        if proc.returncode != 0:
            raise HarnessError(
                "%s/%s %s run failed (exit %s):\n%s"
                % (program, language, phase, proc.returncode, describe_failure(proc))
            )
        got = (proc.stdout or "").strip()
        if got != expected:
            raise HarnessError(
                "%s/%s %s checksum mismatch: expected %r, got %r\n%s"
                % (program, language, phase, expected, got, describe_failure(proc, 800))
            )

    def measure_runtime(
        self, language, program, cmd, expected, runs=None, warmups=None, phase="runtime"
    ):
        runs = self.args.runs if runs is None else runs
        warmups = self.args.warmups if warmups is None else warmups
        for _ in range(warmups):
            proc, _ = timed_run(cmd, self.env, cwd=self.root, timeout=self.args.run_timeout)
            self.validate_output(proc, expected, language, program, "warm-up")
        times = []
        for _ in range(runs):
            proc, elapsed = timed_run(cmd, self.env, cwd=self.root, timeout=self.args.run_timeout)
            self.validate_output(proc, expected, language, program, phase)
            times.append(elapsed)
        summary = {
            "runs_s": [round(value, 6) for value in times],
            "median_s": round(statistics.median(times), 6),
            "min_s": round(min(times), 6),
            "max_s": round(max(times), 6),
            "warmups": warmups,
        }
        summary.update(summarize_runs(times))
        return summary

    def measure_memory(self, language, program, cmd, expected):
        result = peak_memory_run(cmd, self.env, self.root)
        stdout = result.get("stdout") or ""
        returncode = result.get("returncode")
        fake = subprocess.CompletedProcess(
            cmd, returncode if returncode is not None else 0, stdout, result.get("stderr") or ""
        )
        self.validate_output(fake, expected, language, program, "memory")
        peak = result.get("peak_bytes")
        return {
            "peak_mib": round(peak / (1024.0 * 1024.0), 2) if peak else None,
            "method": result.get("method"),
            "note": result.get("note"),
        }

    # -- independent oracles and data scales ------------------------------

    def verify_oracles(self):
        """Compare the expected checksums with scripts/oracles.py."""
        checked = [program for program in self.programs if program in oracles.oracle_programs()]
        report = {
            "module": "scripts/oracles.py",
            "programs": [],
            "scales": {},
            "mismatches": [],
        }
        for program in checked:
            report["programs"].append(program)
            expected = oracles.expected(program)
            if program in oracles.SCALES:
                report["scales"][program] = oracles.expected_scales(program)
            suite_expected = PROGRAMS[program]["expected"]
            if expected != suite_expected:
                report["mismatches"].append(
                    "%s: oracle gives %r, the suite expects %r"
                    % (program, expected, suite_expected)
                )
        if report["mismatches"]:
            raise HarnessError(
                "independent oracle mismatch: " + "; ".join(report["mismatches"])
            )
        return report

    @staticmethod
    def scale_entry(entry, scale_name, scale_spec, expected_by_scale):
        return entry["scales"].setdefault(
            scale_name,
            {
                "args": list(scale_spec["args"]),
                "workload": scale_spec.get("workload"),
                "expected": expected_by_scale.get(scale_name),
                "languages": {},
            },
        )

    # -- main loop --------------------------------------------------------

    def run(self):
        results = {
            "schema_version": 1,
            "generated_at": now_iso(),
            "harness": "scripts/bench.py",
            "host": machine_info(),
            "toolchains": self.toolchain_info(),
            "settings": {
                "runs": self.args.runs,
                "warmups": self.args.warmups,
                "compile_repeats": self.compile_repeats,
                "quick": self.args.quick,
                "build_mode": self.args.build_mode,
                "lsaca_build_backend": self.default_backend,
                "lsaca_cmake_flag": self.cmake_flag,
                "official_timeout_s": self.args.official_timeout,
                "memory": not self.args.no_memory,
                "programs": self.programs,
                "languages": self.languages,
                "scales": self.scale_names,
                "scale_runs": self.scale_runs,
                "compile_only_programs": [
                    program for program in self.programs if PROGRAMS[program].get("compile_only")
                ],
                "child_temp_dir": rel_path(self.tmp_dir, self.root),
                "path_prepended": self.path_prepend,
            },
            "lsaca_build": {
                "mode": None,
                "compiler": rel_path(self.compiler, self.root) if self.compiler else None,
                "default_backend": self.default_backend,
                "cmake_flag_available": self.cmake_flag,
                "official_attempt_error": None,
            },
            "programs": {},
            "warnings": self.warnings,
        }
        # A workload may restrict the languages it covers (compile-only
        # workloads only exist for lsaca). Drop it with a warning when the
        # caller's language selection leaves nothing to measure.
        program_languages = {}
        for program in self.programs:
            allowed = PROGRAMS[program].get("languages")
            languages = [
                language
                for language in self.languages
                if allowed is None or language in allowed
            ]
            if not languages:
                self.warnings.append(
                    "%s skipped: none of the selected languages covers this workload"
                    % program
                )
            program_languages[program] = languages
        total = sum(len(languages) for languages in program_languages.values())
        done = 0
        # Verify every expected checksum against the independent reference
        # implementations before running anything (scripts/oracles.py).
        oracle_report = self.verify_oracles()
        results["oracle_verification"] = oracle_report
        scale_expected = oracle_report["scales"]
        for program in self.programs:
            spec = PROGRAMS[program]
            compile_only = bool(spec.get("compile_only"))
            is_project = bool(spec.get("project"))
            if is_project and not self.project_dir(spec).is_dir():
                raise HarnessError(
                    "missing benchmark project for %s: %s"
                    % (program, rel_path(self.project_dir(spec), self.root))
                )
            if is_project:
                sources = {
                    "lsaca": rel_path(self.project_entry_point(spec), self.root)
                }
            else:
                sources = {
                    language: rel_path(self.src_path(program, language), self.root)
                    for language in program_languages[program]
                }
            scales = spec.get("scales") or {}
            entry = {
                "expected": spec["expected"],
                "description": spec["description"],
                "workload": spec["workload"],
                "compile_only": compile_only,
                "sources": sources,
                "languages": {},
            }
            if scales and not compile_only:
                entry["scales"] = {}
            for language in program_languages[program]:
                done += 1
                if not self.available(language):
                    reason = self.unavailable_reason(language)
                    self.warnings.append("%s/%s skipped: %s" % (program, language, reason))
                    entry["languages"][language] = {"skipped": reason}
                    if scales:
                        for scale_name, scale_spec in scales.items():
                            if scale_name not in self.scale_names:
                                continue
                            scale_entry = self.scale_entry(
                                entry, scale_name, scale_spec, scale_expected.get(program, {})
                            )
                            scale_entry["languages"][language] = {"skipped": reason}
                    continue
                outdir = self.build_dir(program, language)
                if is_project:
                    # Multi-file and package workloads only exist for lsaca and
                    # are built from a project directory rather than one source file.
                    compile_record = self.build_project(program, spec, outdir)
                else:
                    src = self.src_path(program, language)
                    if not src.is_file():
                        raise HarnessError(
                            "missing source file for %s/%s: %s"
                            % (program, language, rel_path(src, self.root))
                        )
                    if language == "lsaca":
                        compile_record = self.build_lsaca(program, src, outdir)
                    elif language in ("c", "rust"):
                        compile_record = self.build_native(language, program, src, outdir)
                    else:
                        compile_record = {
                            "kind": "interpreted",
                            "exe": None,
                            "note": "interpreted language: no ahead-of-time compile step",
                        }
                # Record artifact sizes for the results tables.
                if compile_record.get("exe"):
                    exe_path = self.root / compile_record["exe"]
                    if exe_path.is_file():
                        compile_record["exe_bytes"] = exe_path.stat().st_size
                elif language in ("python", "node"):
                    source_path = self.src_path(program, language)
                    if source_path.is_file():
                        compile_record["source_bytes"] = source_path.stat().st_size
                if compile_only:
                    entry["languages"][language] = {
                        "compile": compile_record,
                        "runtime": None,
                        "memory": None,
                    }
                    eprint(
                        "[%d/%d] %-12s %-6s  compile=%-26s (compile-only)"
                        % (
                            done,
                            total,
                            program,
                            language,
                            _compile_summary(compile_record),
                        )
                    )
                    continue
                command = self.program_command(language, program, compile_record["exe"])
                runtime = self.measure_runtime(language, program, command, spec["expected"])
                memory = None
                if not self.args.no_memory:
                    memory = self.measure_memory(language, program, command, spec["expected"])
                entry["languages"][language] = {
                    "compile": compile_record,
                    "runtime": runtime,
                    "memory": memory,
                }
                eprint(
                    "[%d/%d] %-12s %-6s  compile=%-26s median=%9.2f ms  peak=%s"
                    % (
                        done,
                        total,
                        program,
                        language,
                        _compile_summary(compile_record),
                        runtime["median_s"] * 1000.0,
                        ("%.1f MiB" % memory["peak_mib"])
                        if memory and memory["peak_mib"]
                        else "n/a",
                    )
                )
                if scales:
                    for scale_name in self.scale_names:
                        scale_spec = scales.get(scale_name)
                        if scale_spec is None:
                            continue
                        scale_entry = self.scale_entry(
                            entry, scale_name, scale_spec, scale_expected.get(program, {})
                        )
                        scale_args = [str(value) for value in scale_spec["args"]]
                        if not scale_args:
                            scale_entry["languages"][language] = {
                                "runtime": dict(runtime),
                                "memory": memory,
                                "note": "same configuration as the primary measurement "
                                        "(default arguments)",
                            }
                            continue
                        scale_cmd = command + scale_args
                        scale_runtime = self.measure_runtime(
                            language,
                            program,
                            scale_cmd,
                            scale_entry["expected"],
                            runs=self.scale_runs,
                            warmups=0,
                            phase="scale " + scale_name,
                        )
                        scale_memory = None
                        if not self.args.no_memory:
                            scale_memory = self.measure_memory(
                                language, program, scale_cmd, scale_entry["expected"]
                            )
                        scale_entry["languages"][language] = {
                            "runtime": scale_runtime,
                            "memory": scale_memory,
                        }
                        eprint(
                            "[%d/%d] %-12s %-6s  scale=%-6s median=%9.2f ms"
                            % (
                                done,
                                total,
                                program,
                                language,
                                scale_name,
                                scale_runtime["median_s"] * 1000.0,
                            )
                        )
            results["programs"][program] = entry
        results["lsaca_build"]["mode"] = self.lsaca_mode
        results["lsaca_build"]["official_attempt_error"] = (
            tail(self.official_attempt_error, 2000) if self.official_attempt_error else None
        )
        results["warnings"] = self.warnings
        results["validation"] = "all measured runs matched the expected checksum"
        return results


def _compile_summary(record):
    if record is None:
        return "n/a"
    kind = record.get("kind")
    if kind == "lsaca-official":
        return "cold %.3f s" % record["cold_s"]
    if kind == "lsaca-fallback":
        return "emit-c+gcc %.3f s" % record["total_s"]
    if kind == "native":
        return "%.3f s" % record["median_s"]
    return "n/a (interpreted)"


# ---------------------------------------------------------------------------
# Markdown rendering
# ---------------------------------------------------------------------------


def fmt_seconds(value):
    if value is None:
        return "n/a"
    if value >= 10.0:
        return "%.2f" % value
    return "%.3f" % value


def fmt_runtime(record):
    if not record or record.get("median_s") is None:
        return "n/a"
    return "%.1f (%.1f)" % (record["median_s"] * 1000.0, record["min_s"] * 1000.0)


def fmt_memory(record):
    if not record or record.get("peak_mib") is None:
        return "n/a"
    return "%.1f" % record["peak_mib"]


def fmt_bytes(value):
    if value is None:
        return "n/a"
    return "{:,}".format(int(value))


def render_scale_table(results):
    """Rows for the runtime-by-data-scale table, plus the language columns."""
    languages = [l for l in LANGUAGES if l in results["settings"]["languages"]]
    rows = []
    for program in results["programs"]:
        entry = results["programs"][program]
        scales = entry.get("scales") or {}
        for scale_name in results["settings"].get("scales") or []:
            scale = scales.get(scale_name)
            if not scale:
                continue
            cells = [program, scale_name]
            for language in languages:
                record = (scale.get("languages") or {}).get(language) or {}
                cells.append(fmt_runtime(record.get("runtime")))
            rows.append("| " + " | ".join(cells) + " |")
    return rows, languages


def render_artifact_table(results):
    table = [
        "| program | lsaca executable (bytes) | lsaca generated C (bytes) | "
        "C executable (bytes) | Rust executable (bytes) |",
        "| --- | ---: | ---: | ---: | ---: |",
    ]
    for program in results["programs"]:
        entry = results["programs"][program]
        languages = entry.get("languages") or {}
        lsaca_compile = (languages.get("lsaca") or {}).get("compile") or {}
        c_compile = (languages.get("c") or {}).get("compile") or {}
        rust_compile = (languages.get("rust") or {}).get("compile") or {}
        label = program
        if entry.get("compile_only"):
            label = program + " (compile-only)"
        cells = [
            label,
            fmt_bytes(lsaca_compile.get("exe_bytes")),
            fmt_bytes(lsaca_compile.get("generated_c_bytes")),
            fmt_bytes(c_compile.get("exe_bytes")),
            fmt_bytes(rust_compile.get("exe_bytes")),
        ]
        table.append("| " + " | ".join(cells) + " |")
    return table


def render_markdown(results):
    host = results["host"]
    tools = results["toolchains"]
    programs = list(results["programs"])
    runtime_programs = [
        program for program in programs if not results["programs"][program].get("compile_only")
    ]
    compile_only_programs = [
        program for program in programs if results["programs"][program].get("compile_only")
    ]
    languages = [l for l in LANGUAGES if l in results["settings"]["languages"]]
    lines = []
    lines.append("# lsaca cross-language benchmarks")
    lines.append("")
    lines.append("Generated: %s" % results["generated_at"])
    lines.append("Harness: python scripts/bench.py (see benchmarks/README.md)")
    lines.append("")
    lines.append("## Environment")
    lines.append("")
    lines.append("- OS: %s" % host["platform"])
    lines.append(
        "- CPU: %s (%s logical CPUs)"
        % (host.get("cpu") or "unknown", host.get("logical_cpus"))
    )
    lines.append("- RAM: %s GiB" % host.get("ram_gib"))
    lines.append("- lsaca: %s (%s)" % (tools.get("lsaca"), tools.get("lsaca_compiler")))
    lines.append("- lsaca build backend: %s" % (tools.get("lsaca_build_backend") or "unknown"))
    lines.append("- gcc: %s" % tools.get("gcc"))
    lines.append("- rustc: %s" % tools.get("rustc"))
    lines.append("- Python: %s" % tools.get("python"))
    lines.append("- Node.js: %s" % tools.get("node"))
    if tools.get("cmake"):
        lines.append("- cmake: %s" % tools["cmake"])
    if tools.get("ninja"):
        lines.append("- ninja: %s" % tools["ninja"])
    lines.append("- lsaca build mode: %s" % (results["lsaca_build"].get("mode") or "n/a"))
    lines.append("")
    lines.append(
        "## Compile time (seconds, median of %d runs; lower is better)"
        % results["settings"]["compile_repeats"]
    )
    lines.append("")
    lines.append(
        "| program | lsaca cold build (default back end) | lsaca cached build | "
        "lsaca emit-c + gcc | gcc -O2 | rustc -O | Python 3 | Node.js |"
    )
    lines.append("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    for program in programs:
        entry = results["programs"][program]["languages"]
        lsaca_compile = (entry.get("lsaca") or {}).get("compile") or {}
        if lsaca_compile.get("kind") == "lsaca-official":
            cold = fmt_seconds(lsaca_compile.get("cold_s"))
            cached = fmt_seconds(lsaca_compile.get("cached_median_s"))
            fallback = "n/a"
        elif lsaca_compile.get("kind") == "lsaca-fallback":
            cold = "n/a"
            cached = "n/a"
            fallback = fmt_seconds(lsaca_compile.get("total_s"))
        else:
            cold = cached = fallback = "n/a"
        c_compile = (entry.get("c") or {}).get("compile") or {}
        rust_compile = (entry.get("rust") or {}).get("compile") or {}
        label = program
        if results["programs"][program].get("compile_only"):
            label = program + " (compile-only)"
        row = [
            label,
            fmt_seconds(lsaca_compile.get("cold_s")),
            fmt_seconds(lsaca_compile.get("cached_median_s")),
            fallback,
            fmt_seconds(c_compile.get("median_s")),
            fmt_seconds(rust_compile.get("median_s")),
            "n/a",
            "n/a",
        ]
        lines.append("| " + " | ".join(row) + " |")
    lines.append("")
    if results["lsaca_build"].get("mode") == "official":
        lines.append(
            "> lsaca cold build: the default `lsaca build -r`, repeated --compile-repeats "
            "times (default 3), each repeat starting from a fresh LSACA_CACHE_DIR. "
            "Since 1.2 the default build back end is the compiler's built-in direct C compiler "
            "back end: it emits the generated C and compiles it together with the cached runtime "
            "translation units using gcc. The cached build repeats the command against the same "
            "cache directory (the runtime objects and the content-addressed project are reused, "
            "so it mostly just re-links). The compiler still supports the older CMake + Ninja "
            "path via `lsaca build -r --cmake`; the harness does not measure it by default. "
            "Cold and cached compile times are medians of --compile-repeats runs (default 3); "
            "latest.json stores every run plus the minimum and maximum."
        )
        lines.append("")
    if results["lsaca_build"].get("mode") == "fallback":
        lines.append(
            "> lsaca fallback: the default lsaca build could not be driven in this environment, "
            "so the lsaca numbers are lsaca emit-c plus a direct gcc -O2 -DNDEBUG compile of the "
            "generated C. The cold/cached columns are shown as n/a."
        )
        lines.append("")
    if compile_only_programs:
        lines.append(
            "> %s: compile-only workload(s). They measure how the lsaca build time "
            "scales with program size and project layout; they are not executed in "
            "the runtime or peak-memory tables."
            % ", ".join(compile_only_programs)
        )
        lines.append("")
        project_notes = []
        for name in compile_only_programs:
            project_kind = (PROGRAMS.get(name) or {}).get("project_kind")
            if project_kind == "package":
                project_notes.append(
                    "%s is a package with path dependencies built in package mode (no "
                    "file argument; the manifest is discovered from the package "
                    "directory)" % name
                )
            elif project_kind == "modules":
                project_notes.append(
                    "%s is a multi-module program built from its crate root file, which "
                    "loads the sibling module files" % name
                )
        if project_notes:
            lines.append("> " + "; ".join(project_notes) + ".")
            lines.append("")
    if runtime_programs:
        lines.append("## Runtime (median (min), milliseconds; lower is better)")
        lines.append("")
        lines.append("| language | " + " | ".join(runtime_programs) + " |")
        lines.append("| --- | " + " | ".join("---:" for _ in runtime_programs) + " |")
        for language in languages:
            cells = [LANGUAGE_LABELS[language]]
            for program in runtime_programs:
                record = results["programs"][program]["languages"].get(language) or {}
                cells.append(fmt_runtime(record.get("runtime")))
            lines.append("| " + " | ".join(cells) + " |")
        lines.append("")
        lines.append("## Peak memory (MiB, peak working set; lower is better)")
        lines.append("")
        lines.append("| language | " + " | ".join(runtime_programs) + " |")
        lines.append("| --- | " + " | ".join("---:" for _ in runtime_programs) + " |")
        for language in languages:
            cells = [LANGUAGE_LABELS[language]]
            for program in runtime_programs:
                record = results["programs"][program]["languages"].get(language) or {}
                cells.append(fmt_memory(record.get("memory")))
            lines.append("| " + " | ".join(cells) + " |")
        lines.append("")
    scale_rows, scale_languages = render_scale_table(results)
    if scale_rows:
        lines.append("## Runtime by data scale (median (min), milliseconds; lower is better)")
        lines.append("")
        lines.append(
            "| program | scale | "
            + " | ".join(LANGUAGE_LABELS[language] for language in scale_languages)
            + " |"
        )
        lines.append(
            "| --- | --- | " + " | ".join("---:" for _ in scale_languages) + " |"
        )
        lines.extend(scale_rows)
        lines.append("")
        lines.append(
            "> The medium scale reuses the primary measurement above (default "
            "arguments); the small and large scales pass explicit arguments, listed "
            "under Data scales below."
        )
        lines.append("")
    lines.append("## Artifact sizes (bytes)")
    lines.append("")
    lines.extend(render_artifact_table(results))
    lines.append("")
    oracle = results.get("oracle_verification") or {}
    if oracle.get("programs"):
        oracle_scale_lines = sum(
            len(scale_lines) for scale_lines in oracle.get("scales", {}).values()
        )
        lines.append("## Independent oracles")
        lines.append("")
        lines.append(
            "> scripts/oracles.py reimplements every executed workload and recomputes "
            "its checksum line without running lsaca: %d program checksums and %d "
            "data-scale checksums agree with the expected output (mismatches: %d)."
            % (
                len(oracle["programs"]),
                oracle_scale_lines,
                len(oracle.get("mismatches") or []),
            )
        )
        lines.append("")
    lines.append("## Workloads")
    lines.append("")
    for program in programs:
        spec = results["programs"][program]
        if spec.get("compile_only"):
            lines.append(
                "- %s: %s; compile-only (expected stdout %s, not measured by this harness)"
                % (program, spec["description"], spec["expected"])
            )
        else:
            lines.append(
                "- %s: %s; expected stdout %s"
                % (program, spec["description"], spec["expected"])
            )
    lines.append("")
    scale_programs = [
        program for program in programs if results["programs"][program].get("scales")
    ]
    if scale_programs:
        lines.append("## Data scales")
        lines.append("")
        for program in scale_programs:
            scale_matrix = results["programs"][program]["scales"]
            parts = []
            for scale_name in results["settings"].get("scales") or []:
                scale = scale_matrix.get(scale_name)
                if not scale:
                    continue
                args_text = (
                    " ".join(str(value) for value in scale.get("args") or []) or "(default)"
                )
                parts.append(
                    "%s: args %s -> %s" % (scale_name, args_text, scale.get("expected"))
                )
            lines.append("- %s: %s" % (program, "; ".join(parts)))
        lines.append("")
    if results.get("warnings"):
        lines.append("## Warnings")
        lines.append("")
        for warning in results["warnings"]:
            lines.append("- " + warning)
        lines.append("")
    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------


def parse_args(argv):
    parser = argparse.ArgumentParser(
        description="Cross-language benchmarks for the lsaca compiler.",
        formatter_class=argparse.ArgumentDefaultsHelpFormatter,
    )
    parser.add_argument(
        "--quick", action="store_true", help="fewer repetitions (3 runtime runs, 1 compile run)"
    )
    parser.add_argument("--runs", type=int, default=7, help="measured runtime runs per benchmark")
    parser.add_argument("--warmups", type=int, default=1, help="warm-up runtime runs per benchmark")
    parser.add_argument(
        "--compile-repeats",
        type=int,
        default=3,
        help="compiler invocations per native/fallback compile measurement",
    )
    parser.add_argument(
        "--build-mode",
        choices=["auto", "official", "fallback"],
        default="auto",
        help="lsaca build strategy: auto tries the default lsaca build then falls back; "
        "official fails hard; fallback uses emit-c + gcc directly",
    )
    parser.add_argument(
        "--official-timeout",
        type=float,
        default=120.0,
        help="timeout in seconds for one default ('official') lsaca build",
    )
    parser.add_argument(
        "--run-timeout", type=float, default=180.0, help="timeout in seconds for one benchmark run"
    )
    parser.add_argument(
        "--compiler",
        default=None,
        help="path to the lsaca executable (default target/release/lsaca.exe)",
    )
    parser.add_argument(
        "--programs", default=None, help="comma separated subset of: " + ",".join(PROGRAMS)
    )
    parser.add_argument(
        "--languages", default=None, help="comma separated subset of: " + ",".join(LANGUAGES)
    )
    parser.add_argument(
        "--scale",
        dest="scales",
        default=None,
        help="comma separated subset of the data scales: "
        + ",".join(oracles.SCALE_NAMES)
        + " (default: every scale a workload defines)",
    )
    parser.add_argument(
        "--scale-runs",
        type=int,
        default=3,
        help="measured runtime runs per small/large data scale",
    )
    parser.add_argument(
        "--list-scales",
        action=
        "store_true",
        help="list the small/medium/large scale matrix and exit",
    )
    parser.add_argument(
        "--json",
        default=None,
        help="raw results JSON path (default benchmarks/results/latest.json)",
    )
    parser.add_argument(
        "--md", default=None, help="markdown tables path (default benchmarks/results/latest.md)"
    )
    parser.add_argument("--no-memory", action="store_true", help="skip peak memory measurement")
    parser.add_argument("--root", default=None, help="repository root (default: parent of this script)")
    parser.add_argument("--list", action="store_true", help="list programs and languages and exit")
    args = parser.parse_args(argv)
    if args.quick:
        args.runs = min(args.runs, 3)
        args.compile_repeats = 1
        args.scale_runs = min(args.scale_runs, 2)
    if args.runs < 1:
        parser.error("--runs must be >= 1")
    if args.warmups < 0:
        parser.error("--warmups must be >= 0")
    if args.compile_repeats < 1:
        parser.error("--compile-repeats must be >= 1")
    if args.scale_runs < 1:
        parser.error("--scale-runs must be >= 1")
    if args.scales:
        args.scales = [item.strip() for item in args.scales.split(",") if item.strip()]
        unknown = [item for item in args.scales if item not in oracles.SCALE_NAMES]
        if unknown:
            parser.error("unknown scale(s): %s" % ", ".join(unknown))
    if args.programs:
        args.programs = [item.strip() for item in args.programs.split(",") if item.strip()]
        unknown = [item for item in args.programs if item not in PROGRAMS]
        if unknown:
            parser.error("unknown program(s): %s" % ", ".join(unknown))
    if args.languages:
        args.languages = [item.strip() for item in args.languages.split(",") if item.strip()]
        unknown = [item for item in args.languages if item not in LANGUAGES]
        if unknown:
            parser.error("unknown language(s): %s" % ", ".join(unknown))
    return args


def main(argv=None):
    args = parse_args(argv)
    if args.list:
        print("programs: " + ", ".join(PROGRAMS))
        print("languages: " + ", ".join(LANGUAGES))
        compile_only = [name for name, spec in PROGRAMS.items() if spec.get("compile_only")]
        if compile_only:
            print("compile-only: " + ", ".join(compile_only))
        scalable = [name for name, spec in PROGRAMS.items() if spec.get("scales")]
        if scalable:
            print("scalable: " + ", ".join(scalable))
        alternatives = [name for name, spec in PROGRAMS.items() if spec.get("alternative")]
        if alternatives:
            print("alternative implementations: " + ", ".join(alternatives))
        return 0
    if args.list_scales:
        for program, scale_specs in oracles.SCALES.items():
            if program not in PROGRAMS:
                continue
            expected_lines = oracles.expected_scales(program)
            for scale_name in oracles.SCALE_NAMES:
                if scale_name not in scale_specs:
                    continue
                spec = scale_specs[scale_name]
                args_text = " ".join(str(value) for value in spec["args"]) or "(default)"
                print(
                    "%-18s %-6s args=%-20s expected=%s"
                    % (program, scale_name, args_text, expected_lines[scale_name])
                )
        return 0
    root = Path(args.root).resolve() if args.root else REPO_ROOT
    if not (root / "benchmarks" / "programs").is_dir():
        eprint("error: %s does not look like the lsaca repository root" % root)
        return 2
    args.root = str(root)
    harness = Harness(args)
    harness.compile_repeats = args.compile_repeats
    json_path = (
        Path(args.json).resolve() if args.json else root / "benchmarks" / "results" / "latest.json"
    )
    md_path = (
        Path(args.md).resolve() if args.md else root / "benchmarks" / "results" / "latest.md"
    )
    try:
        harness.ensure_compiler()
        eprint(
            "[bench] lsaca compiler: %s (%s)"
            % (rel_path(harness.compiler, root), harness.lsaca_version)
        )
        eprint(
            "[bench] tools: gcc=%s rustc=%s node=%s"
            % (harness.tools["gcc"], harness.tools["rustc"], harness.tools["node"])
        )
        eprint(
            "[bench] settings: runs=%d warmups=%d compile_repeats=%d build_mode=%s quick=%s"
            % (
                args.runs,
                args.warmups,
                harness.compile_repeats,
                args.build_mode,
                args.quick,
            )
        )
        results = harness.run()
    except HarnessError as exc:
        eprint("")
        eprint("BENCHMARK FAILED: %s" % exc)
        return 2
    json_path.parent.mkdir(parents=True, exist_ok=True)
    json_path.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    markdown = render_markdown(results)
    md_path.parent.mkdir(parents=True, exist_ok=True)
    md_path.write_text(markdown, encoding="utf-8")
    print(markdown, end="")
    eprint("")
    eprint("[bench] raw results: %s" % json_path)
    eprint("[bench] markdown:    %s" % md_path)
    if results["warnings"]:
        eprint("[bench] warnings:")
        for warning in results["warnings"]:
            eprint("[bench]   - " + warning)
    return 0


if __name__ == "__main__":
    sys.exit(main())
