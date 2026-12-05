#!/usr/bin/env python3
"""Execute the behavioural claims in docs/language/limitations.md.

Each case below is the smallest program that demonstrates one row of the
limitation table.  The script runs the current compiler in "check" mode and
requires either a successful check (an accepted construct) or a specific
diagnostic code and message fragment (a rejected construct).  A row that no
longer behaves as documented fails the gate, so the page cannot drift away from
the compiler silently.

Rows that describe measured performance (the compiler-scaling row) are not
checked here; the benchmark process in ROADMAP.md owns those numbers.

Usage:
    python scripts/check_limitations.py --bin ./target/release/lsaca
"""

from __future__ import annotations

import argparse
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LIMITATIONS = ROOT / "docs" / "language" / "limitations.md"


@dataclass(frozen=True)
class Case:
    """One executable claim from the limitation table."""

    area: str
    name: str
    source: str
    # None means the program must be accepted.  Otherwise the compiler must
    # exit non-zero with this diagnostic code and every message fragment.
    code: str | None = None
    contains: tuple[str, ...] = ()


CASES: tuple[Case, ...] = (
    # Reference storage: direct reference fields are accepted since 2.2.0.
    Case(
        area="Reference storage",
        name="direct_reference_field",
        source="""\
struct View<'a> { data: &'a i64 }

fn main() {
    let x = 1i64;
    let view = View { data: &x };
    println!("{}", view.data);
}
""",
    ),
    # Reference storage: containers of references are still rejected.
    Case(
        area="Reference storage",
        name="vec_of_references_field",
        source="""\
struct Holder<'a> { items: Vec<&'a i64> }

fn main() {}
""",
        code="E0498",
        contains=("references cannot be stored in this type", "Vec<&i64>"),
    ),
    Case(
        area="Reference storage",
        name="closure_captures_reference",
        source="""\
fn main() {
    let n = 1i64;
    let r = &n;
    let f = || *r;
    println!("{}", f());
}
""",
        code="E0498",
        contains=("references cannot be captured by closures",),
    ),
    # Mutable references: a struct with a heap field and a struct with a
    # reference field are both mutable-borrow targets.
    Case(
        area="Mutable references",
        name="mutable_struct_with_vec_field",
        source="""\
struct Bag { items: Vec<i64> }

fn touch(b: &mut Bag) {
    b.items.push(1i64);
}

fn main() {
    let mut bag = Bag { items: Vec::new() };
    touch(&mut bag);
    println!("{}", bag.items.len());
}
""",
    ),
    Case(
        area="Mutable references",
        name="mutable_struct_with_reference_field",
        source="""\
struct Holder<'a> { value: &'a i64 }

fn touch<'a>(h: &mut Holder<'a>) {
    println!("{}", h.value);
}

fn main() {
    let x = 1i64;
    let mut h = Holder { value: &x };
    touch(&mut h);
}
""",
    ),
    # Mutable references: every array is rejected, though Vec/slices work.
    Case(
        area="Mutable references",
        name="mutable_array_rejected",
        source="""\
fn touch(a: &mut [i64; 2]) {
    a[0] = 1i64;
}

fn main() {
    let mut a = [1i64, 2i64];
    touch(&mut a);
}
""",
        code="E0498",
        contains=(
            "mutable references to [i64; 2] are not supported",
        ),
    ),
    # Mutable references: an Option/Result payload must be a plain value.
    Case(
        area="Mutable references",
        name="mutable_option_string_rejected",
        source="""\
fn touch(o: &mut Option<String>) {
    *o = None;
}

fn main() {
    let mut o: Option<String> = None;
    touch(&mut o);
}
""",
        code="E0498",
        contains=(
            "mutable references to Option<String> are not supported",
        ),
    ),
    Case(
        area="Mutable references",
        name="mutable_option_i64_accepted",
        source="""\
fn touch(o: &mut Option<i64>) {
    *o = Some(2i64);
}

fn main() {
    let mut o: Option<i64> = None;
    touch(&mut o);
    println!("{}", o.unwrap_or(0i64));
}
""",
    ),
    # Borrow granularity: Vec borrows stay whole-container.
    Case(
        area="Borrow granularity",
        name="two_vec_elements_conflict",
        source="""\
fn bump(a: &mut i64, b: &mut i64) {
    *a += 1;
    *b += 1;
}

fn main() {
    let mut values = vec![1i64, 2i64];
    bump(&mut values[0], &mut values[1]);
}
""",
        code="E0499",
        contains=("cannot borrow values as mutable more than once at a time",),
    ),
    # Borrow checker in one expression: distinct places are accepted.
    Case(
        area="Borrow checker in one expression",
        name="two_local_mutable_borrows_accepted",
        source="""\
fn bump(a: &mut i64, b: &mut i64) {
    *a += 1;
    *b += 1;
}

fn main() {
    let mut x = 1i64;
    let mut y = 2i64;
    bump(&mut x, &mut y);
    println!("{}", x + y);
}
""",
    ),
    Case(
        area="Borrow checker in one expression",
        name="two_field_mutable_borrows_accepted",
        source="""\
struct Pair { a: i64, b: i64 }

fn bump(a: &mut i64, b: &mut i64) {
    *a += 1;
    *b += 1;
}

fn main() {
    let mut pair = Pair { a: 1i64, b: 2i64 };
    bump(&mut pair.a, &mut pair.b);
    println!("{}", pair.a + pair.b);
}
""",
    ),
    Case(
        area="Borrow checker in one expression",
        name="same_local_mutable_borrow_rejected",
        source="""\
fn bump(a: &mut i64, b: &mut i64) {
    *a += 1;
    *b += 1;
}

fn main() {
    let mut x = 1i64;
    bump(&mut x, &mut x);
}
""",
        code="E0499",
        contains=("cannot borrow x as mutable more than once at a time",),
    ),
    Case(
        area="Borrow checker in one expression",
        name="short_circuit_and_accepted",
        source="""\
fn take(a: &mut i64) -> bool {
    *a += 1;
    true
}

fn main() {
    let mut x = 1i64;
    let mut y = 2i64;
    if take(&mut x) && take(&mut y) {
        println!("{}", x + y);
    }
}
""",
    ),
    Case(
        area="Borrow checker in one expression",
        name="short_circuit_or_accepted",
        source="""\
fn take(a: &mut i64) -> bool {
    *a += 1;
    false
}

fn main() {
    let mut x = 1i64;
    let mut y = 2i64;
    if take(&mut x) || take(&mut y) {
        println!("{}", x + y);
    }
}
""",
    ),
    # Borrow checker in one expression: there is no + on references, so the
    # old "combining two borrows with +" example can never reach the borrow
    # checker at all.
    Case(
        area="Borrow checker in one expression",
        name="no_plus_operator_on_references",
        source="""\
fn main() {
    let mut x = 1i64;
    let mut y = 2i64;
    let z = &mut x + &mut y;
    println!("{}", z);
}
""",
        code="E0369",
        contains=("cannot be applied to type &mut i64",),
    ),
    # Reference storage: an Option<&T> field is still rejected, while the same
    # type is already a legal value type (local, parameter, return value).
    Case(
        area="Reference storage",
        name="option_reference_field",
        source="""\
struct Holder<'a> { item: Option<&'a i64> }

fn main() {}
""",
        code="E0498",
        contains=("references cannot be stored in this type", "Option<&i64>"),
    ),
    Case(
        area="Reference storage",
        name="option_reference_local",
        source="""\
fn main() {
    let x = 1i64;
    let o: Option<&i64> = Some(&x);
    println!("{}", o.unwrap());
}
""",
    ),
    Case(
        area="Reference storage",
        name="result_reference_local",
        source="""\
fn main() {
    let x = 1i64;
    let r: Result<&i64, i64> = Ok(&x);
    println!("{}", r.unwrap());
}
""",
    ),
    # Move checking: a reference returned by a consuming unwrap and a
    # projection through a reference-typed field both keep the referent loan
    # alive, so moving the referent is E0505.
    Case(
        area="Move checking",
        name="option_unwrap_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let o: Option<&String> = Some(&s);
    let view = o.unwrap();
    consume(s);
    println!("{}", *view);
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="reference_field_projection_blocks_move",
        source="""\
struct Holder<'a> { value: &'a String }

fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let h = Holder { value: &s };
    let view = &h.value;
    consume(s);
    println!("{}", **view);
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    # Lifetimes: a lifetime used only as a type argument of a user type is
    # reported unused (E0392), although it is used by Row<'a>.
    Case(
        area="Lifetimes",
        name="lifetime_type_argument_reported_unused",
        source="""\
struct Row<'a> { name: &'a String }

struct Table<'a> { row: Row<'a>, mark: i64 }

fn main() {}
""",
        code="E0392",
        contains=("lifetime parameter 'a' is never used",),
    ),
)


def documented_areas() -> dict[str, list[str]]:
    """Return the first cell of every row in the limitation table."""
    areas: dict[str, list[str]] = {}
    for line in LIMITATIONS.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| "):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) < 3 or cells[0].startswith("---") or cells[0] == "Area":
            continue
        areas[cells[0]] = cells
    return areas


def run_case(binary: Path, workdir: Path, case: Case) -> list[str]:
    """Run one case and return a list of failure messages."""
    path = workdir / f"{case.name}.ls"
    path.write_text(case.source, encoding="utf-8")
    try:
        result = subprocess.run(
            [str(binary), "check", str(path)],
            capture_output=True,
            text=True,
            timeout=120,
        )
    except subprocess.TimeoutExpired:
        return [f"{case.name}: check did not finish within 120 s"]
    output = (result.stdout + result.stderr).strip()
    if case.code is None:
        if result.returncode == 0:
            return []
        first = "\n    ".join(output.splitlines()[:4])
        return [f"{case.name}: expected the program to be accepted, got exit "
                f"{result.returncode}:\n    {first}"]
    problems: list[str] = []
    if result.returncode == 0:
        problems.append(f"{case.name}: expected error[{case.code}], "
                        f"but the program was accepted")
    needle = f"error[{case.code}]"
    if needle not in output:
        problems.append(f"{case.name}: expected {needle} in the diagnostics")
    for fragment in case.contains:
        if fragment not in output:
            problems.append(f"{case.name}: diagnostic is missing {fragment!r}")
    if problems:
        first = "\n    ".join(output.splitlines()[:6])
        problems.append(f"    compiler output:\n    {first}")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin", required=True, type=Path,
                        help="path to the lsaca binary")
    args = parser.parse_args()
    if not args.bin.is_file():
        print(f"limitations: binary not found: {args.bin}", file=sys.stderr)
        return 1
    areas = documented_areas()
    missing = sorted({case.area for case in CASES} - set(areas))
    if missing:
        print("limitations: rows missing from docs/language/limitations.md: "
              + ", ".join(missing), file=sys.stderr)
        return 1
    failures: list[str] = []
    with tempfile.TemporaryDirectory(prefix="lsaca-limitations-") as tmp:
        workdir = Path(tmp)
        for case in CASES:
            failures.extend(run_case(args.bin, workdir, case))
    rejected = sum(1 for case in CASES if case.code is not None)
    accepted = len(CASES) - rejected
    if failures:
        print(f"limitations: {len(failures)} failure(s) across {len(CASES)} "
              f"checks", file=sys.stderr)
        for failure in failures:
            print(failure, file=sys.stderr)
        return 1
    print(f"limitations: {len(CASES)} checks pass ({rejected} rejection, "
          f"{accepted} acceptance) against docs/language/limitations.md")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
