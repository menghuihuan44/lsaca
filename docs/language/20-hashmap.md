# HashMap<K, V>

Version 1.5.0 added `HashMap<K, V>`, a builtin generic hash map; version 1.6.0
replaced its table with a Swiss Table and added `char` to the key types. Like
`Vec<T>` the map is a managed value type: it owns its keys and values and
releases them when the map is dropped; keys and values that are themselves
heap values are managed through ORC reference counting. A `HashMap` is
move-only — `let other = map;` moves the map, and `.clone()` produces an
independent copy of the table when the key and value types are cloneable — so
it is passed to functions by value or by
reference like any other value (see [Ownership and
moves](11-ownership-and-moves.md)).

In 2.0 the map is described in the `std::collections` module: the type stays
builtin (its declaration in the `std` crate is a marker that the compiler maps
to the builtin table) and the API described here is unchanged. The prelude
re-export puts the bare name `HashMap` in scope in every module without an
import; an explicit import is written `use std::hash_map::HashMap;`.
(`use std::collections::HashMap` is not accepted: the `collections` module path
resolves associated items such as `std::collections::HashMap::new()`, not the
type itself.) See the standard library reference for
[HashMap](../stdlib/collections/hash-map.md).

Version 2.2.0 made the lookups borrowed: `get` takes the key by reference
(`map.get(&key)`) and returns `Option<&V>`, while `get_mut` returns
`Option<&mut V>`; both avoid cloning the stored value. Version 2.3.0 made
iteration borrowed as well: `map.iter()` yields `(&K, &V)`, `map.keys()`
yields `&K`, `map.values()` yields `&V`, and `for (key, value) in &map`
iterates without cloning or consuming the map. Version 2.3.0 also added
`HashMap::from`. Version 2.4.0 added the entry idioms `get_or_insert` and
`get_or_insert_with`. Version 2.8.0 allows shared references as map values
through the storage grammar introduced in 2.6 and 2.7, and adds the borrowed
`Entry` value from
[RFC 0008](../../rfcs/0008-borrowed-map-values-and-entry.md); the earlier
[RFC 0002](../../rfcs/0002-hashmap-entry.md) records the original proposal.

Unlike `Vec`, the key type is restricted: it must be one of `i64`, `u64`,
`isize`, `usize`, `bool`, `String` or `char`. The value type may be any valid
value type, including move-only types and types that implement `Drop`. Since
2.8.0 the value type may also store shared references, using the same storage
grammar as `Vec` and user-defined types; keys stay owned and keep the closed key
set. See [Borrowed map values](#borrowed-map-values). Mutable-reference values
(`HashMap<K, &'a mut V>`), `Rc` payloads and `'static` fields remain `E0498`.
The pointer-sized integer types hash like the other integer types.

The list is exhaustive: in particular `i32` is not a key type, even though it is
the default integer type since 2.1.0, and neither are `i8`, `i16`, `u8`, `u16`
or `u32`. A map declared with one of those keys is rejected with `E0277`, whose
diagnostic reads "HashMap keys must be one of i64, u64, isize, usize, bool, char
or String, found i32". Use `i64` (or another listed integer type) as the key and
let the context choose it for unsuffixed literals: `counts.insert(1, 1)` on a
`HashMap<i64, i64>` stores an `i64` key.

## Creating a map

`HashMap::new()` creates an empty map. The type arguments come from the binding
annotation, a parameter or return type, or the turbofish:

```ls
fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();
    counts.insert(String::from("a"), 1);
    counts.insert(String::from("b"), 2);
    println!("{}", counts.len());
    println!("{}", counts.is_empty());
}
```

Output:
```text
2
false
```

The turbofish form names the type arguments explicitly:

```ls
fn main() {
    let mut ages = HashMap::<String, i64>::new();
    ages.insert(String::from("ana"), 30);
    let key = String::from("ana");
    println!("{:?}", ages.get(&key));
}
```

Output:
```text
Some(30)
```

`HashMap::new()` also takes its type arguments from a return type or a
parameter type; for example a function declared as `fn empty() -> HashMap<i64,
String>` can return `HashMap::new()` directly. If no context determines both
type arguments, the compiler reports `E0282`.

`HashMap::from` builds a map from a `Vec<(K, V)>` of owned pairs:

```ls
fn main() {
    let ages: HashMap<String, i64> = HashMap::from(vec![
        (String::from("ana"), 30),
        (String::from("bo"), 25),
        (String::from("ana"), 31),
    ]);
    println!(
        "{} {:?}",
        ages.len(),
        ages.get(&String::from("ana"))
    );
}
```

Output:
```text
2 Some(31)
```

The pairs are inserted in vector order, so a repeated key keeps the **last**
value; the earlier value is dropped exactly as an overwriting `insert` would
drop it. A `Vec<(K, V)>` is the pair source because it is the one collection
the language can build directly with `vec![`...`]` and iterate without cloning.
There is no `FromIterator` trait and no implicit conversion: `HashMap::from`
takes that vector by value. The turbofish `HashMap::<K, V>::from(...)` also
works, and the binding can otherwise infer both type arguments from the
pairs.

`HashSet::from(Vec<K>)` is the matching set constructor; it keeps the first
occurrence of each key and its `elements()` order is the set's insertion order:

```ls
fn main() {
    let set: HashSet<i64> = HashSet::from(vec![4i64, 4i64, 2i64, 7i64]);
    println!("{} {:?}", set.len(), set.elements());
}
```

Output:
```text
3 [4, 2, 7]
```

## Methods

| Method | Signature (informal) | Ownership |
| --- | --- | --- |
| `HashMap::new()` | `→ HashMap<K, V>` | creates an empty map |
| `HashMap::from(pairs)` | `Vec<(K, V)> → HashMap<K, V>` | moves every pair into the map; a repeated key keeps the last value |
| `insert(key, value)` | `→ Option<V>` | moves both arguments into the map; returns the previous value for the key, if any |
| `get(&key)` | `→ Option<&V>` | borrows the key argument; returns a shared reference to the stored value, no clone |
| `get_mut(&key)` | `→ Option<&mut V>` | borrows the key argument; returns a mutable reference to the stored value; needs a mutable binding |
| `get_or_insert(key, default)` | `→ &mut V` | moves the key and the default; inserts the default when the key is absent and returns a mutable reference to the stored value; the default is dropped when the key is already present |
| `get_or_insert_with(key, f)` | `→ &mut V` | moves the key; `f` has type `fn() -> V`, is called only when the key is absent, and its result is inserted; returns a mutable reference to the stored value |
| `entry(key)` | `→ Entry<K, V>` | moves the key into an `Entry` that mutably borrows the map; needs a mutable binding; see [Entry API](#entry-api) |
| `get_with(key, f)` | `→ Option<U>` | copies the key argument; `f` has type `Fn(&V) -> U` and is called with a reference to the stored value |
| `contains_key(key)` | `→ bool` | copies the key argument |
| `remove(key)` | `→ Option<V>` | copies the key argument; moves the stored value out of the map |
| `len()` | `→ usize` | number of entries |
| `is_empty()` | `→ bool` | true when the map has no entries |
| `clear()` | `(&mut self)` | removes every entry |
| `iter()` | `→ iterator of (&K, &V)` | borrows the map; does not clone or consume it |
| `keys()` | `→ iterator of &K` | borrows the map; does not clone the keys |
| `values()` | `→ iterator of &V` | borrows the map; does not clone the values |

`insert`, `remove`, `get_mut`, `entry` and `clear` mutate the map, so they need
a mutable binding (`let mut map`); the other methods take `&self` and work on a
shared binding. On a map whose value type stores references, `get_mut` and
`entry` are rejected with `E0498` (see
[Borrowed map values](#borrowed-map-values)).


Keys are compared by value. A `String` key is compared by its text, so
`String::from("a")` finds an entry inserted with a different `String` holding
the same bytes.

## Reading and writing entries

`insert` moves the key and the value into the map and returns the value that
was stored for that key before, if any. A map insertion always replaces:

```ls
fn main() {
    let mut ages: HashMap<String, i64> = HashMap::new();
    let first = ages.insert(String::from("ana"), 30);
    let second = ages.insert(String::from("ana"), 31);
    println!("{:?} {:?}", first, second);
    let key = String::from("ana");
    println!("{:?}", ages.get(&key));
}
```

Output:
```text
None Some(30)
Some(31)
```

`get` and `get_mut` take the key by reference (`&K`), and `contains_key`,
`remove` and `get_with` copy the key argument, so in every case the caller
keeps ownership of it. This example looks up a `String` key and then prints
the same local again:

```ls
fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();
    counts.insert(String::from("a"), 1);

    let lookup = String::from("a");
    println!("{:?}", counts.get(&lookup));
    println!("{}", counts.contains_key(lookup));
    println!("{}", lookup);
}
```

Output:
```text
Some(1)
true
a
```

`get` returns a borrowed `Option<&V>`: it does not clone the stored value, so it
works for every value type. The map stays usable; the returned reference borrows
from it until the last use of that reference.

```ls
fn main() {
    let mut names: HashMap<i64, String> = HashMap::new();
    names.insert(1, String::from("one"));

    let value = names.get(&1);
    println!("{:?}", value);
    println!("{}", names.len());
}
```

Output:
```text
Some("one")
1
```

`get_mut` returns `Option<&mut V>` and writes through the returned reference.
A `match` or `if let` can use the call directly as its scrutinee: the mutable
borrow lasts for the whole match, assigning through the bound reference modifies
the stored value in place, and the map is usable again once the match ends:

```ls
fn main() {
    let mut totals: HashMap<String, i64> = HashMap::new();
    totals.insert(String::from("a"), 10);

    let key = String::from("a");
    match totals.get_mut(&key) {
        Some(value) => { *value += 5; }
        None => {}
    }
    println!("{:?}", totals.get_with(key, |value| *value));
}
```

Output:
```text
Some(15)
```

`get_or_insert` combines a lookup and an insertion. The key and the default
are moved into the call. When the key is already present the stored value is
returned and the default is dropped; when it is absent the default is inserted:

```ls
fn main() {
    let mut totals: HashMap<String, i64> = HashMap::new();
    *totals.get_or_insert(String::from("a"), 0) += 5;
    *totals.get_or_insert(String::from("a"), 100) += 7;
    println!("{:?}", totals.get(&String::from("a")));
}
```

Output:
```text
Some(12)
```

`get_or_insert_with` computes the default lazily. Its second argument has the
language's function-value type `fn() -> V` (the language has no generic methods),
so a named function or a closure with that signature works, capturing or not.
Closures capture by value: a capturing closure sees a snapshot of its captures
taken when it was created, not the caller's live variables. The function is
called only when the key is absent:

```ls
fn compute() -> i64 {
    println!("computing");
    return 4;
}

fn main() {
    let mut cache: HashMap<String, i64> = HashMap::new();
    *cache.get_or_insert_with(String::from("a"), compute) += 1;
    *cache.get_or_insert_with(String::from("a"), compute) += 1;
    println!("{:?}", cache.get(&String::from("a")));
}
```

Output:
```text
computing
Some(6)
```

Both methods return a mutable reference like `get_mut`, so the map stays
borrowed until the last use of that reference; they need a mutable binding. An
insertion may grow and rehash the table, so the implementation always looks the
entry up again after inserting rather than holding a reference across the
insertion. The returned reference comes from that fresh lookup.

`get_with` copies the key argument and avoids cloning the value. It takes the key
and a closure `Fn(&V) -> U` and returns the closure's result instead:

```ls
fn main() {
    let mut names: HashMap<i64, String> = HashMap::new();
    names.insert(1, String::from("one"));

    let length = names.get_with(1, |value| value.len());
    println!("{:?}", length);
}
```

Output:
```text
Some(3)
```

`remove` returns the stored value as an owned `Option<V>` and leaves the map
without that entry:

```ls
fn main() {
    let mut scores: HashMap<String, i64> = HashMap::new();
    scores.insert(String::from("a"), 1);
    scores.insert(String::from("b"), 2);

    let removed = scores.remove(String::from("a"));
    println!("{:?} {}", removed, scores.len());
    println!("{}", scores.is_empty());
}
```

Output:
```text
Some(1) 1
false
```

## Iterating the map

`iter()`, `keys()` and `values()` all borrow the map and yield references;
none of them clones an entry and none consumes the map. A `for` loop borrows
the map directly when the loop expression is `&map`: `for (key, value) in
&map` is the loop form of `map.iter()`.

```ls
fn main() {
    let mut scores: HashMap<String, i64> = HashMap::new();
    scores.insert(String::from("a"), 1);
    scores.insert(String::from("bb"), 2);

    let mut total: i64 = 0;
    for (key, value) in &scores {
        total += (key.len() as i64) * *value;
    }
    println!("{} {}", total, scores.len());

    let mut key_chars: i64 = 0;
    for key in scores.keys() {
        key_chars += key.len() as i64;
    }
    let mut value_total: i64 = 0;
    for value in scores.values() {
        value_total += *value;
    }
    println!("{} {}", key_chars, value_total);

    let mut weighted: i64 = 0;
    for (key, value) in scores.iter() {
        weighted += (key.len() as i64) + *value * 2;
    }
    println!("{} {}", weighted, scores.is_empty());
}
```

Output:
```text
5 2
3 3
9 false
```

The loop bindings are references: `key` has type `&String` and `value` has type
`&i64`. Method calls such as `key.len()` work through the reference; arithmetic
needs `*value`. The map cannot be mutated while one of these borrows is alive:
collect the changes into a local and apply them after the loop, or iterate
`&mut map` when only shared access to keys is needed (a map has no mutable
iteration over its values yet).

The order is the map's internal slot order. It is deterministic for a given
sequence of operations, but it is **not** insertion order and it is not
guaranteed across releases, so the output shown above prints only
order-independent sums.

## Equality and formatting

Two maps compare equal with `==` when they hold the same keys mapped to equal
values; insertion order does not matter. `==` requires the key type and the
value type to support `==` themselves:

```ls
fn main() {
    let mut first: HashMap<i64, i64> = HashMap::new();
    first.insert(1, 10);
    first.insert(2, 20);

    let mut second: HashMap<i64, i64> = HashMap::new();
    second.insert(2, 20);
    second.insert(1, 10);

    println!("{}", first == second);
}
```

Output:
```text
true
```

`{}` and `{:?}` print the entries in slot order in the form `{key: value, ...}`;
display formatting on a map falls back to debug formatting, like other
aggregates:

```ls
fn main() {
    let mut map: HashMap<i64, i64> = HashMap::new();
    map.insert(1, 10);
    println!("{}", map);
}
```

Output:
```text
{1: 10}
```

## Key types

The key type must be `i64`, `u64`, `isize`, `usize`, `bool`, `String` or `char`.
Other key types are rejected at the point where the map type is formed:

```ls,compile-fail
fn main() {
    let mut map: HashMap<Vec<i64>, i64> = HashMap::new();
    map.insert(vec![1], 2);
}
```

Error:
```text
error[E0277]: HashMap keys must be one of i64, u64, isize, usize, bool, char or String, found Vec<i64>
  --> example-16.ls:2:18
   |
 2 |     let mut map: HashMap<Vec<i64>, i64> = HashMap::new();
   |                  ^^^^^^^
   = note: only the listed key types are supported; use a struct field or a String key instead

lsaca: example-16.ls: could not compile example-16.ls due to previous error(s)
```

A `char` is a `Copy` scalar and a valid key type. Characters compare by
scalar value, so `'a'` and `'\u{61}'` are the same key:

```ls
fn main() {
    let mut letters: HashMap<char, i64> = HashMap::new();
    letters.insert('a', 1);
    letters.insert('é', 2);

    println!("{:?} {:?}", letters.get(&'a'), letters.get(&'\u{61}'));
    println!("{}", letters.contains_key('é'));
    println!("{}", letters.len());
}
```

Output:

```text
Some(1) Some(1)
true
2
```

## The table

Since 1.6.0 the map is a Swiss Table, the design popularised by Abseil's
`flat_hash_map`:

* every slot has a control byte holding a 7-bit hash fragment (H2), so a probe
  compares 16 slots at once with a portable SWAR mask instead of following a
  linear probe chain;
* slots are organised in groups of 16, and the group is selected from the upper
  hash bits; the table grows at a 7/8 load factor, which keeps probe groups
  short even when the table is nearly full;
* deleted slots become tombstones that are reused before the table grows, and
  `clear()` marks every slot deleted while keeping the allocated table for
  reuse;
* the hash is a deterministic 64-bit hash with a fixed seed (a wyhash-style
  mixer over the key bytes, integers mixed as their bit pattern, characters as
  their scalar value), so the same sequence of operations produces the same
  table in every run. It is not a cryptographic hash and is not designed to
  resist adversarial keys.

The memory layout and the C ABI are internal and changed in 1.6.0. C projects
emitted by earlier releases must be regenerated with the 1.6.0 compiler.

### Slot order and iteration

`iter()`, `keys()`, `values()`, borrowed `for` loops and the printed form of
a map all walk the slots in ascending slot order. That order is deterministic
for a given sequence of operations, but it is not insertion order and it is not
a language guarantee: do not sort or compare programs by output order, and do
not assume it stays the same across releases. A borrowed iteration holds a
shared borrow of the map for its whole lifetime; inserting or removing entries
while an iterator is alive is rejected by the borrow checker.

Borrowed map iteration is implemented by reading the table's occupied slots
directly through compiler intrinsics; it does not materialize a key/value
vector. `keys()` and `values()` therefore allocate nothing per element, and
`iter()` yields references into the table's storage. Mutating the map can move
entries (growth rehashes every slot), which is exactly why the borrow checker
does not allow it during iteration.

### Performance expectations

The layout is a growth and predictability change, not a uniform speedup. Do not
assume a 1.6.0 map is always faster than the 1.5.0 open-addressed one: the
benchmark suite measures `hashmap_i64` and `hashmap_string` on the same
machine as every other workload, and its numbers are the only ones this
documentation quotes - see [Benchmarks](21-benchmarks.md).

## Values that cannot be cloned

`get`, `get_mut`, `get_with`, `iter()`, `keys()` and `values()` borrow from
the map, so they all work for any value type, including a type that implements
`Drop`. Iterating `values()` now visits each stored value through a
reference; no clone is required:

```ls
struct Guard {
    name: String,
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    let mut guards: HashMap<i64, Guard> = HashMap::new();
    guards.insert(1, Guard { name: String::from("g") });
    for guard in guards.values() {
        println!("{}", guard.name);
    }
}
```

Output:

```text
g
drop g
```

`iter()` yields the pair of references, and `get`/`get_mut`/`get_with` inspect
one value without cloning it; `get_with` hands a reference to the stored value
to a closure and returns the closure result.

## Borrowed map values

Since 2.8.0 a map value may store a shared reference. The value type uses the
same storage grammar as `Vec` since 2.6.0 and tuples and user-defined types
since 2.7.0, so all of these are accepted when the referent outlives the map:

* `HashMap<String, &'a String>`;
* `HashMap<String, Vec<&'a String>>`;
* `HashMap<String, Row<'a>>` when `Row` declares the lifetime;
* `HashMap<String, (&'a String, i64)>`;
* a nested `HashMap<String, HashMap<String, &'a String>>`.

Keys remain owned values from the closed key set. Mutable-reference values
(`HashMap<K, &'a mut V>`), `Rc` payloads and `'static` fields remain `E0498`;
the E0498 message now names `HashMap` values among the supported positions.
Map reference values are never retained, released, traced or dropped by ORC: the
map stores the pointer, and the compiler alone tracks the loan.

The loan is tracked at whole-map granularity, exactly like a `Vec` since 2.6.0
and a user aggregate since 2.7.0. `insert` and `HashMap::from` adopt the loans
of the values they store; `clear` releases them; `get`, `values` and iteration
keep them. `remove`, and the old value displaced by a replacing `insert`, keep
the loan conservatively while the map is still live, so a referent cannot be
moved even after it has been removed. Moving or dropping the referent while the
map still needs the loan is `E0505`; the loan ends at the map's last use.

```ls
fn main() {
    let alpha = String::from("alpha");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("a"), &alpha);
    println!("{}", **map.get(&String::from("a")).unwrap());
    for value in map.values() {
        println!("{}", **value);
    }
    println!("{}", map.len());
}
```

Output:

```text
alpha
alpha
1
```

A map that stores references offers shared access only. `get_mut`,
`get_or_insert`, `get_or_insert_with` and `entry` are rejected with `E0498`,
because each would hand out a mutable reference to a value that stores
references. `get`, `insert`, `remove`, `clear`, `contains_key`, `keys`,
`values` and iteration continue to work.

```ls,compile-fail
fn main() {
    let alpha = String::from("alpha");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("a"), &alpha);
    let moved = alpha;
    println!("{} {}", moved, map.len());
}
```

Error:

```text
error[E0505]: cannot move out of alpha because it is borrowed
  --> example-20.ls:5:17
   |
 5 |     let moved = alpha;
   |                 ^^^^^
   = note: example-20.ls:4:35: shared borrow occurs here
   = note: a move would leave the reference pointing at a value the program no longer owns; clone the value instead of moving it

lsaca: example-20.ls: could not compile example-20.ls due to previous error(s)
```

```ls,compile-fail
fn main() {
    let alpha = String::from("alpha");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("a"), &alpha);
    let key = String::from("a");
    if let Some(value) = map.get_mut(&key) {
        println!("{}", **value);
    }
}
```

Error:

```text
error[E0498]: HashMap::get_mut cannot hand out a mutable value of type &String that stores references; v2.8 only allows shared access to borrowed map values
  --> example-21.ls:6:30
   |
 6 |     if let Some(value) = map.get_mut(&key) {
   |                              ^^^^^^^

lsaca: example-21.ls: could not compile example-21.ls due to previous error(s)
```

## Entry API

Since 2.8.0 [RFC 0008](../../rfcs/0008-borrowed-map-values-and-entry.md) adds a
borrowed entry type to the standard library:

```text
pub struct Entry<'a, K, V> {
    map: &'a mut HashMap<K, V>,
    key: K,
}
```

`HashMap::entry(&mut self, key: K) -> Entry<K, V>` moves the key and returns an
entry that mutably borrows the map. The entry surface is:

| Method | Signature (informal) | Ownership |
| --- | --- | --- |
| `HashMap::entry` | `(&mut self, key: K) → Entry<K, V>` | moves the key; mutably borrows the map |
| `Entry::key` | `(&self) → &K` | borrows the stored key |
| `Entry::or_insert` | `(&mut self, default: V) → &mut V` | inserts `default` when the key is absent, otherwise drops it; returns the value |
| `Entry::or_insert_with` | `(&mut self, f: fn() -> V) → &mut V` | calls `f` only when the key is absent, inserts its result, returns the value |
| `Entry::and_modify` | `(&mut self, f: fn(&mut V)) → &mut Entry<K, V>` | runs `f` when the key is present; returns the entry so `or_insert` can follow |

The entry methods take `&mut self`, not `self`. A by-value method that
returned `&mut V` could not return a reference in the current borrow model (it
would report `E0596`), so the entry is always used through a mutable binding.
`and_modify` returns the entry itself, which is what allows
`entry.and_modify(...).or_insert(...)`.

The entry must be bound to a local first. Chaining directly on the temporary
`map.entry(key)` is `E0596` ("the receiver is not a place expression"), because
the temporary has no place to hold the mutable borrow.

The entry borrows the whole map, and a reference returned by `or_insert` or
`or_insert_with` inherits that loan. The map therefore stays exclusively
borrowed until the returned reference's last use, so mutating or reading it
through another path is `E0506` or `E0502` while the reference is live. Once
both are done, the map is usable again:

```text
let mut entry = counts.entry(key);
let value = entry.or_insert(0);
```

```ls
fn compute() -> i64 {
    40 + 2
}

fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();

    let mut entry = counts.entry(String::from("apple"));
    let value = entry.or_insert(0);
    *value += 1;
    println!("{}", *value);

    let mut entry = counts.entry(String::from("pear"));
    let value = entry.or_insert_with(compute);
    println!("{}", *value);

    let mut entry = counts.entry(String::from("apple"));
    entry.and_modify(|value| *value += 10).or_insert(0);
    println!("{}", counts.get(&String::from("apple")).unwrap());

    let mut entry = counts.entry(String::from("pear"));
    println!("{}", entry.key().len());
    println!("{}", counts.len());
}
```

Output:

```text
1
42
11
4
2
```

The entry covers only maps whose value type stores no references; `entry` on a
borrowed-value map is the `E0498` shown above.

```ls,compile-fail
fn main() {
    let alpha = String::from("alpha");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("a"), &alpha);
    let key = String::from("a");
    let entry = map.entry(key);
    println!("{}", entry.key().len());
}
```

Error:

```text
error[E0498]: HashMap::entry cannot hand out a mutable value of type &String that stores references; v2.8 only allows shared access to borrowed map values
  --> example-23.ls:6:21
   |
 6 |     let entry = map.entry(key);
   |                     ^^^^^

lsaca: example-23.ls: could not compile example-23.ls due to previous error(s)
```

```ls,compile-fail
fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();
    counts.entry(String::from("a")).or_insert(0);
}
```

Error:

```text
error[E0596]: cannot mutate through this receiver: the receiver is not a place expression
  --> example-24.ls:3:5
   |
 3 |     counts.entry(String::from("a")).or_insert(0);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

lsaca: example-24.ls: could not compile example-24.ls due to previous error(s)
```

There is no `Occupied`/`Vacant` enum, no `or_default`, no
`or_insert_with_key`, and no way to move the value out through an entry. When
the key is absent the map is looked up again after the insert, so the returned
reference is always a fresh lookup, and the map stays mutably borrowed while the
entry is live.

## Iterating by value is not supported

A `HashMap` value does not implement `Iterator<T>`, and a map is never
consumed by a `for` loop. Iterating the borrowed form is the supported
operation:

```ls,compile-fail
fn main() {
    let mut scores: HashMap<i64, i64> = HashMap::new();
    scores.insert(1, 2);
    for entry in scores {
        println!("{:?}", entry);
    }
}
```

Error:

```text
error[E0277]: cannot iterate over a value of type HashMap<i64, i64>; for loops require a range, a Vec<T>, a type that implements Iterator<T>, or a borrowed collection (&Vec<T>, &mut Vec<T>, &[T], &mut [T] or &HashMap<K, V>)
  --> example-25.ls:4:18
   |
 4 |     for entry in scores {
   |                  ^^^^^^
   = note: iterate over a borrowed map: for (key, value) in &map

lsaca: example-25.ls: could not compile example-25.ls due to previous error(s)
```

## Known limitations in 2.8.0

* Key types are limited to `i64`, `u64`, `isize`, `usize`, `bool`, `String` and
  `char`; user structs, enums and other types cannot be keys.
* A map whose value type stores references offers shared access only:
  `get_mut`, `get_or_insert`, `get_or_insert_with` and `entry` are `E0498`.
  Its whole-map loan is conservative: `remove` and a replaced value do not
  release the loan early, so the referent cannot be moved until the map's last
  use.
* `Entry` is minimal: there is no `Occupied`/`Vacant` enum, no `or_default`,
  no `or_insert_with_key`, and no moving the value out. Its methods take
  `&mut self`, so the entry must be bound to a local rather than chained
  directly on the `map.entry(key)` temporary.
* `iter()`, `keys()` and `values()` borrow the map; there is no mutable
  iteration over the stored values and no way to remove entries while
  iterating. A map cannot be mutated during a borrowed iteration.
* `get` and `get_mut` borrow the map: `get_mut` needs a mutable binding, and the
  returned reference keeps the map borrowed until the last use of that
  reference (a `match` or `if let` scrutinee ends the borrow at the end of the
  statement).
* The printed order of entries is the internal slot order, not insertion order
  (it is deterministic for a given sequence of operations, but it is not part
  of the documented contract). `HashSet::from` keeps its own insertion order
  in `elements()`; `HashMap` does not.
* The hash is deterministic and non-cryptographic; do not expose a map directly
  to adversarial keys.
* A map is move-only: passing it to a function by value moves it, and
  `let other = map;` moves it. Use `.clone()` for an independent copy or pass a
  reference.

See [Known limitations](limitations.md) for the full list.

## Summary

* `HashMap<K, V>` is a builtin generic map with key types `i64`, `u64`,
  `isize`, `usize`, `bool`, `String` and `char`; the value type may be any
  value type, and since 2.8.0 it may also store a shared reference in the
  supported positions (`HashMap<String, &String>`, `Vec<&String>`, a struct
  with a lifetime, a tuple, or a nested map). Mutable-reference values and
  `Rc` payloads remain `E0498`.
* `HashMap::new()` creates an empty map; `HashMap::from(Vec<(K, V)>)` builds
  one from owned pairs, with the last value winning for a repeated key.
* `insert` moves key and value and returns the previous value; `get(&key)`
  borrows the key and returns `Option<&V>`, `get_mut(&key)` returns
  `Option<&mut V>`; `get_with` inspects through a closure; `remove` moves the
  value out; `contains_key`, `len`, `is_empty` and `clear` round out the API.
* `map.iter()` yields `(&K, &V)`, `map.keys()` yields `&K` and `map.values()`
  yields `&V`; all three borrow the map and clone nothing. `for (key, value) in
  &map` iterates the same pairs.
* `entry(key)` returns `Entry<K, V>`, which mutably borrows the map; bind it
  to a local and call `key`, `or_insert`, `or_insert_with` or `and_modify`.
  A reference returned by `or_insert` or `or_insert_with` keeps the map
  borrowed until its last use. The methods take `&mut self`, and
  `and_modify` returns the entry so `and_modify(...).or_insert(...)` chains.
  There is no `Occupied`/`Vacant` enum, no `or_default` and no
  `or_insert_with_key`.
* `insert`, `remove`, `get_mut`, `entry` and `clear` need a mutable binding.
* A map whose value type stores references keeps its whole-map loan until its
  last use: moving or dropping the referent is `E0505`, while `clear` releases
  the loan. Mutable access to such a map is `E0498`.
* `==` compares contents, ignoring insertion order; `{}` and `{:?}` print the
  entries in slot order.
* There is no iteration over a `HashMap` value by value; you must borrow the
  map to iterate it.

## What next

* Iterators and borrowed loops: [Iterators](19-iterators.md).
* The entry API and borrowed map values:
  [rfcs/0008-borrowed-map-values-and-entry.md](../../rfcs/0008-borrowed-map-values-and-entry.md)
  (the earlier [RFC 0002](../../rfcs/0002-hashmap-entry.md) records the first
  proposal).
* The `std::collections` reference: [HashMap](../stdlib/collections/hash-map.md)
  and [collections](../stdlib/collections/README.md).
* Generic types in general: [Generics](17-generics.md).
* The `Vec` API: [Standard library](15-standard-library.md#vec).
* Ownership and the move checker: [Ownership and moves](11-ownership-and-moves.md).

