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
    # Reference storage: v2.6 stores shared references in the supported
    # owned containers, including nested combinations and fields.
    Case(
        area="Reference storage",
        name="vec_of_references_field",
        source="""\
struct Holder<'a> { items: Vec<&'a i64> }

fn main() {}
""",
    ),
    Case(
        area="Reference storage",
        name="nested_reference_storage",
        source="""\
struct View<'a> {
    items: Vec<Option<&'a i64>>,
    boxed: Box<[&'a i64; 2]>,
    pair: Result<&'a i64, i64>,
}

fn main() {}
""",
    ),
    Case(
        area="Reference storage",
        name="box_and_array_reference_locals",
        source="""\
fn main() {
    let x = 1i64;
    let boxed: Box<&i64> = Box::new(&x);
    let array: [&i64; 2] = [&x, &x];
    let nested: Vec<Option<&i64>> = vec![Some(&x), None];
    println!("{} {} {}", boxed.get(), array[0], nested[0].unwrap());
}
""",
    ),
    Case(
        area="Reference storage",
        name="user_type_composition",
        source="""\
struct Row<'a> { value: &'a i64 }

struct Table<'a> { rows: Vec<Row<'a>>, pair: (&'a i64, i64) }

fn main() {
    let x = 1i64;
    let table = Table { rows: vec![Row { value: &x }], pair: (&x, 2i64) };
    println!("{} {} {}", table.rows.len(), table.rows[0].value, table.pair.0);
}
""",
    ),
    Case(
        area="Reference storage",
        name="mutable_element_rejected",
        source="""\
fn main() {
    let mut x = 1i64;
    let values: Vec<&mut i64> = vec![&mut x];
    println!("{}", values.len());
}
""",
        code="E0498",
        contains=("mutable references cannot be stored in this type", "Vec<&mut i64>"),
    ),
    Case(
        area="Reference storage",
        name="hashmap_reference_values",
        source="""\
fn main() {
    let text = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &text);
    println!("{} {}", map.len(), map.get(&String::from("k")).unwrap().len());
}
""",
    ),
    Case(
        area="Reference storage",
        name="hashmap_nested_reference_values",
        source="""\
fn main() {
    let text = String::from("x");
    let mut map: HashMap<String, Vec<Option<&String>>> = HashMap::new();
    map.insert(String::from("k"), vec![Some(&text)]);
    println!("{}", map.len());
}
""",
    ),
    Case(
        area="Reference storage",
        name="mutable_map_value_rejected",
        source="""\
fn main() {
    let mut text = String::from("x");
    let mut map: HashMap<String, &mut String> = HashMap::new();
    map.insert(String::from("k"), &mut text);
    println!("{}", map.len());
}
""",
        code="E0498",
        contains=("mutable references cannot be stored in this type", "HashMap<String, &mut String>"),
    ),
    Case(
        area="Reference storage",
        name="entry_into_borrowed_map_rejected",
        source="""\
fn main() {
    let text = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &text);
    let mut entry = map.entry(String::from("k"));
    println!("{}", entry.key().len());
}
""",
        code="E0498",
        contains=("HashMap::entry cannot hand out a mutable value",),
    ),
    Case(
        area="Reference storage",
        name="get_mut_on_borrowed_map_rejected",
        source="""\
fn main() {
    let text = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &text);
    let key = String::from("k");
    let value = map.get_mut(&key);
    println!("{}", value.is_some());
}
""",
        code="E0498",
        contains=("HashMap::get_mut cannot hand out a mutable value",),
    ),
    # Borrow granularity: an Entry keeps the whole map exclusively borrowed
    # while the Entry or a value obtained from it is live.
    Case(
        area="Borrow granularity",
        name="entry_keeps_map_borrowed",
        source="""\
fn main() {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut entry = map.entry(String::from("k"));
    let value = entry.or_insert(String::from("v"));
    map.insert(String::from("c"), String::from("x"));
    value.push_str("!");
    println!("{}", value.len());
}
""",
        code="E0506",
        contains=("cannot assign to map because it is borrowed",),
    ),
    Case(
        area="Borrow granularity",
        name="entry_loan_ends_at_last_use",
        source="""\
fn main() {
    let mut map: HashMap<String, String> = HashMap::new();
    let mut entry = map.entry(String::from("k"));
    let value = entry.or_insert(String::from("v"));
    println!("{}", value.len());
    map.insert(String::from("c"), String::from("x"));
    println!("{}", map.len());
}
""",
    ),
    Case(
        area="Reference storage",
        name="rc_reference_payload_rejected",
        source="""\
fn main() {
    let text = String::from("x");
    let shared: Rc<&String> = Rc::new(&text);
    println!("{}", shared.strong_count());
}
""",
        code="E0498",
        contains=("references cannot be stored in this type", "&String"),
    ),
    Case(
        area="Reference storage",
        name="tuple_reference_elements",
        source="""\
fn main() {
    let text = String::from("x");
    let values: Vec<(&String, i64)> = vec![(&text, 1i64)];
    println!("{} {}", values.len(), values[0].0.len());
}
""",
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
    ),
    Case(
        area="Reference storage",
        name="collect_reference_views",
        source="""\
fn main() {
    let owned = vec![String::from("one"), String::from("three")];
    let views: Vec<&String> = owned.iter().collect();
    println!("{} {}", views.len(), views[1].len());
}
""",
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
    Case(
        area="Reference storage",
        name="reference_storage_in_parameters_and_returns",
        source="""\
struct View<'a> {
    v: Vec<&'a i64>,
    b: Box<&'a i64>,
    a: [&'a i64; 2],
    o: Option<&'a i64>,
    r: Result<&'a i64, i64>,
    e: Result<i64, &'a i64>,
}

fn take(v: Vec<&i64>, b: Box<&i64>, a: [&i64; 2], o: Option<&i64>, r: Result<&i64, i64>, e: Result<i64, &i64>) {
    println!("{} {} {} {} {} {}", v.len(), b.get(), a[0], o.unwrap(), r.unwrap(), e.unwrap_or(0));
}

fn make_vec<'a>(x: &'a i64) -> Vec<&'a i64> { vec![x] }
fn make_box<'a>(x: &'a i64) -> Box<&'a i64> { Box::new(x) }
fn make_array<'a>(x: &'a i64) -> [&'a i64; 2] { [x, x] }
fn make_option<'a>(x: &'a i64) -> Option<&'a i64> { Some(x) }
fn make_result<'a>(x: &'a i64) -> Result<&'a i64, i64> { Ok(x) }
fn make_result_err<'a>(x: &'a i64) -> Result<i64, &'a i64> { Err(x) }

fn main() {
    let x = 7i64;
    let view = View { v: vec![&x], b: Box::new(&x), a: [&x, &x], o: Some(&x), r: Ok(&x), e: Err(&x) };
    take(make_vec(&x), make_box(&x), make_array(&x), make_option(&x), make_result(&x), make_result_err(&x));
    println!("{} {} {}", view.v.len(), view.o.unwrap(), view.e.unwrap_err());
}
""",
    ),
    # Reference storage: an Option<&T> field is accepted with an explicit
    # lifetime parameter or with the lifetime omitted entirely.
    Case(
        area="Reference storage",
        name="option_reference_field",
        source="""\
struct Holder<'a> { item: Option<&'a i64> }

fn main() {}
""",
    ),
    Case(
        area="Reference storage",
        name="option_reference_field_implicit_lifetime",
        source="""\
struct Holder { item: Option<&i64> }

fn main() {}
""",
    ),
    Case(
        area="Reference storage",
        name="implicit_reference_field",
        source="""\
struct View { data: &[i64] }

fn main() {
    let values = [1i64, 2, 3];
    let view = View { data: &values };
    println!("{}", view.data.len());
}
""",
    ),
    Case(
        area="Reference storage",
        name="implicit_nested_reference_storage",
        source="""\
struct View {
    items: Vec<Option<&i64>>,
    boxed: Box<[&i64; 2]>,
    pair: Result<&i64, i64>,
}

fn main() {
    let x = 1i64;
    let view = View {
        items: vec![Some(&x), None],
        boxed: Box::new([&x, &x]),
        pair: Ok(&x),
    };
    println!("{} {}", view.items.len(), view.pair.unwrap());
}
""",
    ),
    Case(
        area="Reference storage",
        name="implicit_lifetime_on_a_generic_user_type",
        source="""\
struct Slice<T> { items: &[T] }

fn main() {
    let values = [1i64, 2, 3];
    let slice: Slice<i64> = Slice { items: &values };
    println!("{}", slice.items.len());
}
""",
    ),
    Case(
        area="Reference storage",
        name="annotated_reference_field",
        source="""\
struct View<'a> { data: &'a [i64] }

fn main() {
    let values = [1i64, 2, 3];
    let view = View { data: &values };
    println!("{}", view.data.len());
}
""",
    ),
    Case(
        area="Lifetimes",
        name="underscore_reference_field_rejected",
        source="""\
struct Holder { item: &'_ i64 }

fn main() {}
""",
        code="E0106",
        contains=("missing lifetime specifier",),
    ),
    Case(
        area="Lifetimes",
        name="unused_lifetime_parameter_rejected",
        source="""\
struct Holder<'a> { item: i64 }

fn main() {}
""",
        code="E0392",
        contains=("lifetime parameter 'a' is never used",),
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
        name="vector_push_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let mut values: Vec<&String> = Vec::new();
    values.push(&s);
    consume(s);
    println!("{}", values.len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="vector_pop_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let mut values = vec![&s];
    let first = values.pop();
    consume(s);
    println!("{}", first.unwrap().len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="vector_copy_out_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let values = vec![&s];
    let first = values[0];
    consume(s);
    println!("{}", first.len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="reference_receiver_copy_out_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let option: Option<&String> = Some(&s);
    let borrowed = &option;
    let view = borrowed.unwrap();
    consume(s);
    println!("{}", view.len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="vector_clear_releases_referent",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let mut values = vec![&s];
    values.clear();
    consume(s);
    println!("{}", values.len());
}
""",
    ),
    Case(
        area="Move checking",
        name="vector_loan_ends_at_last_use",
        source="""\
fn main() {
    let s = String::from("x");
    let values = vec![&s];
    println!("{}", values.len());
    let gone = s;
    println!("{}", gone);
}
""",
    ),
    # Move checking: a HashMap value that stores a shared reference keeps the
    # referent borrowed until the map is cleared or used for the last time.
    Case(
        area="Move checking",
        name="map_insert_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &s);
    consume(s);
    println!("{}", map.len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="map_clear_releases_referent",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &s);
    map.clear();
    consume(s);
    println!("{}", map.len());
}
""",
    ),
    Case(
        area="Move checking",
        name="map_loan_ends_at_last_use",
        source="""\
fn main() {
    let s = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &s);
    println!("{}", map.len());
    let gone = s;
    println!("{}", gone);
}
""",
    ),
    Case(
        area="Move checking",
        name="map_values_iteration_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &s);
    for value in map.values() {
        println!("{}", value.len());
    }
    let gone = s;
    println!("{} {}", map.len(), gone.len());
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
    Case(
        area="Move checking",
        name="user_type_field_blocks_move",
        source="""\
struct Row<'a> { value: &'a String }

fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let row = Row { value: &s };
    consume(s);
    println!("{}", row.value.len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="tuple_reference_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let pair = (&s, 1i64);
    consume(s);
    println!("{}", pair.0.len());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="closure_capture_blocks_move",
        source="""\
fn consume(s: String) {
    println!("{}", s);
}

fn main() {
    let s = String::from("x");
    let view = &s;
    let measure = || view.len();
    consume(s);
    println!("{}", measure());
}
""",
        code="E0505",
        contains=("cannot move out of s because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="collect_reference_blocks_move",
        source="""\
fn consume(values: Vec<String>) {
    println!("{}", values.len());
}

fn main() {
    let owned = vec![String::from("one")];
    let views: Vec<&String> = owned.iter().collect();
    consume(owned);
    println!("{}", views[0].len());
}
""",
        code="E0505",
        contains=("cannot move out of owned because it is borrowed",),
    ),
    Case(
        area="Move checking",
        name="closure_capture_loan_ends_at_last_use",
        source="""\
fn main() {
    let s = String::from("x");
    let view = &s;
    let measure = || view.len();
    println!("{}", measure());
    let gone = s;
    println!("{}", gone);
}
""",
    ),
    # Lifetimes: container fields follow the same lifetime rules as direct
    # reference fields.
    Case(
        area="Lifetimes",
        name="static_reference_field_rejected",
        source="""\
struct Holder { item: &'static i64 }

fn main() {}
""",
        code="E0498",
        contains=("the 'static lifetime is not supported yet",),
    ),
    Case(
        area="Lifetimes",
        name="undeclared_container_lifetime_rejected",
        source="""\
struct Holder<'a> { items: Vec<&'b i64> }

fn main() {}
""",
        code="E0261",
        contains=("use of undeclared lifetime name 'b'",),
    ),
    # Lifetimes: a lifetime used as a type argument of a user type counts as
    # used, so Table<'a> no longer reports the v2.2 E0392 false positive.
    Case(
        area="Lifetimes",
        name="lifetime_type_argument_counts_as_used",
        source="""\
struct Row<'a> { name: &'a String }

struct Table<'a> { row: Row<'a>, mark: i64 }

fn main() {}
""",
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
