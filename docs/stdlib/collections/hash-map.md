# hash_map: HashMap<K, V>

**Status in 2.9.0.** `HashMap` exists since 1.5 and is a builtin generic value
type; in 2.0.0 its implementation moved into the `std` crate on top of compiler
intrinsics. Since 2.2.0 `get` and `get_mut` borrow the key and return
references to the stored value. Version 2.3.0 added borrowed iteration
(`iter`, `keys`, `values`, `for (key, value) in &map`) and
`HashMap::from(Vec<(K, V)>)`. Version 2.4.0 added the entry idioms
`get_or_insert` and `get_or_insert_with`. Version 2.8.0 allows shared
references as map values through the storage grammar of 2.6 and 2.7 and adds the
borrowed `Entry` value from
[RFC 0008](../../../rfcs/0008-borrowed-map-values-and-entry.md). The full
language-level reference is the [`HashMap`](../../language/20-hashmap.md)
chapter.

`HashMap<K, V>` maps keys to values with a Swiss-table-style open-addressing
table. It owns its keys and values, is move-only, and releases them when dropped;
`.clone()` copies the table when `K` and `V` are cloneable.

## Surface

| Method | Signature (informal) | Ownership |
| --- | --- | --- |
| `HashMap::new()` | `() -> HashMap<K, V>` | an empty map |
| `HashMap::from(pairs)` | `(Vec<(K, V)>) -> HashMap<K, V>` | moves the pairs into the map; the last duplicate key wins (2.3.0) |
| `insert(key, value)` | `-> Option<V>` | moves both arguments into the map; returns the previous value for the key |
| `get(&key)` | `-> Option<&V>` | borrows the key argument; returns a shared reference to the stored value, no clone |
| `get_mut(&key)` | `-> Option<&mut V>` | borrows the key argument; returns a mutable reference; needs a mutable map binding |
| `get_or_insert(key, default)` | `-> &mut V` | moves the key and default; inserts the default when absent, otherwise drops it; returns the stored value (2.4.0) |
| `get_or_insert_with(key, f)` | `-> &mut V` | moves the key; calls `f: fn() -> V` only when absent and inserts its result (2.4.0) |
| `entry(key)` | `-> Entry<K, V>` | moves the key into an `Entry` that mutably borrows the map; needs a mutable binding (2.8.0) |
| `get_with(key, f)` | `-> Option<U>` | copies the key; `f: Fn(&V) -> U` |
| `contains_key(key)` | `-> bool` | copies the key argument |
| `remove(key)` | `-> Option<V>` | copies the key argument; moves the stored value out |
| `len` / `is_empty` | `-> usize` / `-> bool` | number of entries / emptiness |
| `clear` | `(&mut self)` | removes every entry |
| `iter` | `(&self)` | borrowed iterator yielding `(&K, &V)` (2.3.0) |
| `keys` / `values` | `(&self)` | borrowed iterators yielding `&K` / `&V`, no clone (2.3.0) |

`insert`, `remove`, `get_mut`, `entry` and `clear` change the map, so they
need a mutable binding (`let mut map`); the other methods take `&self`.
`len()` returns `usize` since 2.1.0, as all lengths do.

## Rules

* The key type must be one of `i64`, `u64`, `isize`, `usize`, `bool`, `char` or
  `String` (`isize` and `usize` were added in 2.0.0). The value type may be any
  value type, including move-only types and types with `Drop`. Since 2.8.0 it
  may also store a shared reference in the positions the storage grammar
  supports (`HashMap<String, &String>`, `Vec<&String>`, a struct with a
  lifetime, a tuple, or a nested map). Mutable-reference values,
  `Rc` payloads and `'static` fields remain `E0498`.
* The narrower integer types are not hashable keys. In particular the
  default integer `i32` cannot be a `HashMap` key, even though integer literals
  default to `i32`; write `HashMap<i64, V>` (or another listed key type) when
  the map is keyed by an integer.
* Keys are compared by value: a `String` key is compared by its text, and
  `bool`/`char` keys are compared by their scalar value.
* `insert` moves both of its arguments. `get` and `get_mut` borrow the key as
  `&K`, so pass `&key`; `get_with`, `contains_key` and `remove` copy the key
  argument. Either way the caller keeps ownership of its key, so a `String` key
  remains usable after the call. `get` and `get_mut` return a reference instead
  of cloning.
* `iter()`, `keys()`, `values()` and `for (key, value) in &map` borrow the
  whole map: it cannot be mutated while the iterator is alive. The items are
  references, so dereference with `*key` / `*value` when an owned value is
  needed, and do not collect borrowed items into a `Vec`.
* A `get_mut` result is a mutable borrow of the map. A `match` or `if let` can
  use the call directly as its scrutinee, and the map is usable again when the
  match ends; while the reference is alive, do not use the map elsewhere.
* Two maps are equal when they hold the same entries, irrespective of hashing or
  insertion order, provided `K` and `V` support `==`.
* `{:?}` prints the entries in internal slot order in the form
  `{key: value, ...}`; insertion order does not matter for equality or lookup,
  and no program may depend on the slot order for correctness. Iteration order
  is deterministic for a given sequence of operations but is not insertion
  order.
* `get_or_insert(key, default)` and `get_or_insert_with(key, f)` combine a
  lookup with an insert and return `&mut V`; they need a mutable map binding.
  The key is moved into the call. `get_or_insert` moves its default too and
  drops it when the key is present; `get_or_insert_with` calls `f` only when
  the key is absent. The returned reference borrows the map like a `get_mut`
  result, so do not use the map again until the reference's last use. On a
  map whose value type stores references, `get_mut`, `get_or_insert`,
  `get_or_insert_with` and `entry` are `E0498`; `get`, `insert`, `remove`,
  `clear`, `contains_key`, `keys`, `values` and iteration still work.
* `get_or_insert_with` is an ordinary method, not a generic method, so its
  second parameter is the concrete function type `fn() -> V`, not a type
  parameter `F`. A named function or a closure with that signature fits.
  Closures capture by value, so a capturing closure sees a snapshot of its
  captures taken when the closure is created, not the caller's live variables.
* Both `get_or_insert` and `get_or_insert_with` always look the entry up again
  after an insertion. Growing the table rehashes it, so a reference obtained
  before the insert would not stay valid; the returned `&mut V` comes from a
  fresh lookup after the insert.
* `entry(key)` returns `Entry<'a, K, V>`, which owns the key and mutably
  borrows the map. It offers `key(&self) -> &K`, `or_insert(&mut self, default:
  V) -> &mut V`, `or_insert_with(&mut self, f: fn() -> V) -> &mut V` and
  `and_modify(&mut self, f: fn(&mut V)) -> &mut Entry<'a, K, V>`. Bind the
  entry to a local first (`let mut entry = map.entry(key); let value =
  entry.or_insert(0);`); chaining on the temporary `map.entry(key)` is
  `E0596` because the receiver is not a place expression. `and_modify`
  returns the entry, so `and_modify(...).or_insert(...)` works. There is no
  `Occupied`/`Vacant` enum, no `or_default`, no `or_insert_with_key`, and no
  moving the value out through an entry.
* `Entry` exists only for value types that store no references; `entry` on a
  borrowed-value map is `E0498`. The entry keeps the map mutably borrowed while
  it is live. When the key is absent, `or_insert` and `or_insert_with` look the
  key up again after inserting, because a growing table rehashes.

## Planned for a later release

The fixed key-type list stays. Borrowed map values and the minimal `Entry`
surface shipped in 2.8.0 ([RFC 0008](../../../rfcs/0008-borrowed-map-values-and-entry.md)).
Remaining work includes reference keys, custom hashers, an `Occupied`/`Vacant`
enum, `or_default`, and moving a value out through an entry; the earlier
[RFC 0002](../../../rfcs/0002-hashmap-entry.md) records the first proposal.

## See also

* [`HashMap` chapter](../../language/20-hashmap.md) - the complete reference.
* [collections index](README.md), [HashSet](hash-set.md),
  [BTreeMap](btree-map.md).
