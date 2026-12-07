# 0008: Borrowed map values and the Entry API

* Status: accepted
* Target release: v2.8
* Author: lsaca compiler team, 2026-12-06
* Supersedes the implementation approach of [RFC 0002](0002-hashmap-entry.md)

## Summary

v2.8 closes the last container gap in the borrow story: a `HashMap<K, V>`
value may store shared references, directly or through the v2.6/v2.7 storage
grammar, and the map owns a loan on every referent it stores. The release also
adds a small, pure-standard-library `Entry` API for maps whose value type owns
no references. `Entry` is expressed with the language's existing reference
fields and map accessors; it needs no new intrinsic and no stable slot address.

RFC 0002 recommended deferring `Entry` until a concrete need appeared. The
need is now the v2.8 contract, but its assumption that the entry must cache a
probe position is rejected here: the stdlib implementation deliberately does a
second lookup on first use. That is slower than Rust's `Entry`, and the
tradeoff buys a much smaller and representation-independent surface.

## Motivation

Maps of borrowed strings are the canonical zero-copy index:

```ls
let words: Vec<String> = text.split(' ');
let mut index: HashMap<String, &String> = HashMap::new();
for word in &words {
    index.insert(word.clone(), word);
}
```

Today this is `E0498`: the value position is validated with the strict
"no references anywhere" storage rule. The workaround is to clone every
value or to keep a parallel `Vec<&String>` and an offset map, which loses the
point of the borrowed view. The same gap blocks `HashMap<String, Vec<&Row>>`
and struct-valued caches that hold views into an owner.

The entry pattern is the second gap. `get_mut` plus `insert` works but spells
out the two-step match and the stdlib already exposes `get_or_insert` and
`get_or_insert_with`. A composable `Entry` value is the natural spelling and
matches the Rust book's word-count example:

```ls
let mut counts: HashMap<String, i64> = HashMap::new();
for word in words {
    *counts.entry(word).or_insert(0) += 1;
}
```

## Design

### 1. Values may store shared references

`HashMap<K, V>` validates `V` with the v2.7 storage grammar instead of the
strict rule: a shared `&'a T`, a tuple, a user struct/enum, `Vec`, `Box`,
array, `Option`, `Result`, or a nested `HashMap` may appear at any value
depth. Keys keep their existing owned key types (integers, `bool`, `char`,
`String`) and never contain references.

Accepted examples:

* `HashMap<String, &'a String>`;
* `HashMap<String, Vec<&'a String>>`;
* `HashMap<String, Row<'a>>` and `HashMap<String, (&'a String, i64)>`;
* `HashMap<String, HashMap<String, &'a String>>`.

Rejected examples: mutable references (`HashMap<String, &'a mut T>`), `Rc`
payloads that contain references, and any position the storage grammar still
rejects. The rejection code stays `E0498` with a message that names the
mutable-reference or unsupported position.

### 2. Whole-map loan ownership

Map granularity is whole-map, exactly like `Vec` in v2.6:

* `insert` and a map constructed from pairs adopt the loans of every stored
  value;
* `clear` releases the map's loans;
* moving or dropping a referent while the map is live is `E0505`;
* moving the map carries its loans to the new owner, and returning it from a
  function carries them to the caller;
* `remove` and the old value returned by a replacing `insert` keep a
  conservative copy of the map's loans on the returned value. The map keeps
  its own copy, so a later `clear` cannot invalidate a value that was removed
  earlier.

The conservative copy means a removed value may keep a referent alive longer
than a precise per-key analysis would. This matches the existing container
tradeoff and is recorded in the limitations page.

### 3. Mutable access to borrowed values is rejected

A `&mut V` would let safe code overwrite a stored reference and lose its loan.
Consequently, when `V` contains references, these operations are `E0498`:

* `get_mut`, `get_or_insert`, `get_or_insert_with`;
* `entry` (the `Entry` surface is available only for borrow-free values);
* any future accessor that hands out `&mut V`.

`insert`, `remove`, `clear`, `get`, `contains_key`, `keys`, `values`, `len`,
iteration over the map, and whole-map moves remain available. `insert` and
`remove` replace or transfer whole values, which the loan rules above handle.

### 4. Entry surface

`Entry` is a standard-library struct, not a compiler builtin:

```ls
pub struct Entry<'a, K, V> {
    map: &'a mut HashMap<K, V>,
    key: K,
}

impl<'a, K, V> Entry<'a, K, V> {
    pub fn key(&self) -> &K;
    pub fn or_insert(&mut self, default: V) -> &mut V;
    pub fn or_insert_with(&mut self, f: fn() -> V) -> &mut V;
    pub fn and_modify(&mut self, f: fn(&mut V)) -> &mut Entry<K, V>;
}

impl<K, V> HashMap<K, V> {
    pub fn entry(&mut self, key: K) -> Entry<K, V>;
}
```

Differences from Rust, all documented in the tutorial:

* methods take `&mut self` instead of consuming `self`; a consuming
  `or_insert(self) -> &'a mut V` cannot return a mutable reference in the
  current borrow model (`E0596`), while `&mut self` composes for the ordinary
  use;
* `or_insert` and `or_insert_with` perform a lookup on first use and do not
  cache a probe position, so they may do two lookups;
* there is no `Occupied`/`Vacant` split, no `or_default`, and no
  `or_insert_with_key`.

The map is mutably borrowed for the entry's whole live range: using the map
directly while an entry is live is `E0506`/`E0502`, and the map becomes usable
again after the entry's last use.

### 5. Lifetimes, ORC and code generation

The entry's lifetime is elided from the `&mut self` receiver and resolved like
other return-elided references. Lifetimes stay erased: no variance, outlives
relations or named-lifetime equality. References in map values and the
`Entry` map field never retain, release, trace or drop their referent;
`Ty::Ref` stays untraceable and `Rc` payloads stay strict. The emitted C must
compile warning-free for construction, insertion, lookup, removal, `clear`,
iteration, entry use and whole-map moves.

### 6. Diagnostics and truth gates

No new diagnostic code is introduced. `E0498` narrows to mutable-reference
map values and mutable access to reference-containing values. The limitations
page and `scripts/check_limitations.py` gain acceptance cases for every new
storage position and rejection cases for every excluded one. The error index
stays at 94 codes.

## Drawbacks

* The conservative whole-map loan can keep referents alive longer than a
  per-key analysis, especially after `remove`;
* `Entry` does two lookups and has a smaller surface than Rust's;
* allowing references as map values widens the storage grammar that every
  later release must keep sound, and the support matrix grows;
* the mutable-access rejection is a new special case in method resolution.

## Alternatives

1. **Keep maps strict.** No new loan cases, but borrowed indexes stay
   impossible and `Entry` would only ever serve owned values.
2. **Rust-style Entry with a probe-position intrinsic.** One lookup and a
   familiar API, but it couples the stdlib to the Swiss-table layout and needs
   new insertion-position intrinsics; RFC 0002's main objection.
3. **Methods only (`or_insert` on the map).** Smaller than `Entry`, but no
   chaining and no `and_modify`; the user explicitly chose the entry surface.
4. **Per-key loan tracking.** More precise than whole-map, but requires a
   loan graph keyed by runtime hash slots, which the safe borrow checker
   cannot express today.

## Compatibility and migration

The change is additive: existing maps of owned values keep their rules and
`HashMap` method signatures are unchanged. Accepting a position that was
previously `E0498` is a relaxation, not a breaking change. Rust migration
notes: `entry` methods take `&mut self` rather than consuming, `or_default` is
unavailable, and borrowed map values cannot be obtained through `get_mut`.

## Unresolved questions

* Should a later release add `or_default` once a `Default` protocol exists?
* Can `Entry` consume `self` if the borrow checker gains a way to return
  `&'a mut V` from a by-value receiver?
* Should per-key loan release be possible after `remove`, or is the
  conservative whole-map copy permanent?
* Nested maps of borrowed values are accepted by the storage grammar; whether
  they deserve dedicated tests and documentation examples is a later-release question.
