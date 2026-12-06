# 6. Collections and iterators

A language becomes useful when data outgrows a single value. lsaca's standard
library provides the same three workhorses as Rust: `Vec<T>` for growable
sequences, `String` for owned text, and `HashMap<K, V>` for keyed lookup. The
iterator API is smaller, but the shape is familiar.

## Vectors

`Vec<T>` stores a growable sequence. `vec!` builds one from a list; `push` adds
and `sort` orders in place:

```ls
fn main() {
    let mut words = vec![
        String::from("the"),
        String::from("quick"),
        String::from("brown"),
        String::from("fox"),
        String::from("jumps"),
        String::from("over"),
        String::from("the"),
        String::from("lazy"),
        String::from("dog"),
    ];
    words.push(String::from("the"));
    words.sort();
    println!("{:?}", words);
    println!("{} words", words.len());
}
```

Output:

```text
["brown", "dog", "fox", "jumps", "lazy", "over", "quick", "the", "the", "the"]
10 words
```

`sort()` works on sequences of integers, floats, booleans, characters and
`String`. There is no `sort_by` in this version, so sorting structs means
sorting a derived key vector and permuting the data yourself. That is a real
gap; it is listed in the [limitations page](../language/limitations.md).

Indexing uses `usize` and panics when out of bounds. `get(index)` returns
`Option<&T>` for the checked form. `first`, `last` and their `_mut` variants
return options instead of panicking. `len()`, `is_empty()`, `insert`, `remove`,
`clear`, `reverse`, `truncate` and `extend` are available; the full list is on
the [Vec reference page](../stdlib/vec.md).

## Strings

A `String` owns a UTF-8 buffer. `len()` counts bytes, not characters;
`char_count()` counts characters. `trim()` returns a borrowed `&str` view:

```ls
fn main() {
    let text = String::from("  Hello, lsaca!  ");
    let trimmed = text.trim();
    println!("{} / {} / {}", trimmed, trimmed.to_uppercase(), trimmed.len());
    for word in trimmed.split_whitespace() {
        println!("word: {}", word);
    }
}
```

Output:

```text
Hello, lsaca! / HELLO, LSACA! / 13
word: Hello,
word: lsaca!
```

`split_whitespace()` yields `&str` pieces and collapses runs of whitespace. The
punctuation stays attached to the words; splitting on a character or string is a
separate method. `to_uppercase()` allocates a new `String`, while `trim()` only
borrows the original, which is why `trimmed` remains valid as long as `text`
does.

## Hash maps

`HashMap<K, V>` is in the prelude; no `use` declaration is needed. Keys are
hashed and the iteration order is unspecified, so sort the keys when output must
be stable:

```ls
fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();

    for word in vec![String::from("the"), String::from("fox"), String::from("the")] {
        let slot = counts.get_or_insert(word.clone(), 0);
        *slot += 1;
    }

    let mut keys = counts.keys().map(|word| word.clone()).collect::<Vec<String>>();
    keys.sort();
    for key in keys {
        println!("{}: {}", key, counts.get(&key).unwrap());
    }
}
```

Output:

```text
fox: 1
the: 2
```

`get_or_insert(key, default)` returns `&mut V`, inserting the default when the
key is absent. It remains the shortest insertion idiom for the counting and
grouping cases in this chapter. Since 2.8.0 there is also the `Entry` API:
`map.entry(key)` returns a borrowed `Entry` whose `or_insert`,
`or_insert_with` and `and_modify` methods are spelled like Rust's. The methods
take `&mut self`, so an entry must be bound before use — chaining directly on
`map.entry(key)` is `E0596`:

```ls
use std::hash_map::HashMap;

fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();
    let mut entry = counts.entry(String::from("the"));
    let value = entry.or_insert(0);
    *value += 1;
    println!("{}", *value);
}
```

Output:

```text
1
```

The API is deliberately small: there is no `Occupied`/`Vacant` enum, no
`or_default`, no `or_insert_with_key` and no moving a value out through an
entry. For values that are expensive to build, `or_insert_with(|| ...)` builds
the default only when the key is absent.

Keys may be `i64`, `u64`, `isize`, `usize`, `bool`, `char` or `String`. An
`i32` key is rejected; use `i64` for counters. This is a deliberate restriction
of the current hasher implementation, not a type-system requirement.

`insert` returns the previous value as `Option<V>`. `remove` returns the removed
value. `get` and `get_mut` return options; `contains_key` takes the key by value,
while `get` takes a reference. That asymmetry is visible in the example:
`counts.get(&key)` but `counts.contains_key(key)`.

## Iterators

`iter()` borrows the elements, `iter_mut()` borrows them mutably and
`into_iter()` consumes the collection. Adapters are lazy; a terminal operation
such as `collect`, `sum`, `count` or `fold` runs the pipeline:

```ls
fn main() {
    let words = vec![String::from("the"), String::from("quick"), String::from("brown")];
    let lengths = words.iter().map(|word| word.len()).collect::<Vec<usize>>();
    let total: usize = lengths.iter().map(|n| *n).sum();
    println!("lengths = {:?}, total = {}", lengths, total);

    let evens: Vec<i32> = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        .into_iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("{:?}", evens);
}
```

Output:

```text
lengths = [3, 5, 5], total = 13
[4, 16, 36, 64, 100]
```

Three details are easy to trip over:

* `filter` passes a reference to the predicate even when the iterator yields
  values, so the closure needs `*n`. `map` receives the value itself.
* `sum` does not dereference for you, so `map(|n| *n)` is needed before it.
* `collect` needs a target type. The turbofish `collect::<Vec<usize>>()` is the
  direct spelling; a `let` annotation works too.

The adapters available today are `map`, `filter`, `filter_map`, `take`,
`skip`, `take_while`, `skip_while`, `enumerate`, `rev`, `flat_map`, `zip`,
`chain` and `step_by`. The terminals are `collect`, `fold`, `sum`, `product`,
`count`, `any`, `all`, `find`, `position`, `last`, `nth`, `reduce`, `min`,
`max`, `inspect` and `for_each`. `cloned()` and `copied()` do not exist yet;
write `map(|value| value.clone())` or `map(|value| *value)` instead.

`enumerate()` yields `(usize, T)` pairs, which is the direct replacement for
index loops when the position matters:

```ls
fn main() {
    for (index, word) in vec!["alpha", "beta"].iter().enumerate() {
        println!("{}: {}", index, *word);
    }
}
```

Output:

```text
0: alpha
1: beta
```

The vector's elements are inferred as `&str` here, so `iter()` yields `&&str`. The
loop variable is therefore one reference too deep to print as text; `*word`
reaches the `&str` and prints `alpha` rather than its quoted debug form. This
is the static-reference branch of the literal rule from chapter 3.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| `Vec<T>` | `Vec::new`, `vec!`, `push`, `len`, indexing | Same | **Same.** |
| `String` | Owned UTF-8, `len` in bytes | Same | **Same.** |
| `HashMap<K, V>` | In `std::collections`, needs `use` | In the prelude, no `use` | **Design tradeoff.** The prelude is larger so beginner programs have fewer imports; the cost is a bigger namespace and less explicit provenance. |
| `sort` | `sort` and `sort_by` | `sort` only, restricted element types | **Not implemented yet.** A comparator-based sort needs function values and a generic algorithm; the current `sort` is a shell sort over supported scalar types. |
| `Entry` API | `entry(k).or_insert(v)` with `Occupied`/`Vacant` | Since 2.8.0 `entry(k)` returns a borrowed `Entry` with `or_insert`, `or_insert_with`, `and_modify` and `key`, plus the older `get_or_insert` | **Different model.** Entry methods take `&mut self`, so bind the entry to a local before use; chaining on the temporary is `E0596`. No `Occupied`/`Vacant`, `or_default`, `or_insert_with_key` or moving a value out. |
| HashMap key types | Any `Eq + Hash` type | `i64`, `u64`, `isize`, `usize`, `bool`, `char`, `String` | **Different model.** The hasher is monomorphic over a closed key set; `i32` is not in it. |
| `cloned()` / `copied()` | Yes | No | **Not implemented yet.** Use `map` with an explicit clone or dereference. |
| `sum` type inference | `sum::<T>()` or annotation; auto-deref not needed when items are values | Same, but the closure often needs `*` | **Design tradeoff.** Iterator item types are explicit references in more places; this follows from the simpler iterator model. |
| `collect::<Vec<_>>()` | Yes | `collect::<Vec<T>>()` | **Same.** |
| Iteration order of `HashMap` | Unspecified | Unspecified | **Same.** Never rely on it for output. |
| Package manager | Cargo fetches crates | Path dependencies only | **Not implemented yet.** The standard library is embedded; there is no registry. |

The API surface is close enough that Rust code often compiles after removing
`use` lines and a few adapters. The difference that still requires a real
rewrite is missing `sort_by`; `Entry` code works after binding the entry to a
local, and `get_or_insert` remains available for the simple insertion case.

### Migrating from Rust

* Remove `use std::collections::HashMap`: the collections are in the
  prelude.
* Replace `sort_by` with `sort` for the supported scalar element types,
  and remember that HashMap keys are limited to the built-in key set.
* Keep `entry` code, but bind it first: `let mut entry = map.entry(k);`
  then `let value = entry.or_insert(v);`. `and_modify` returns the entry so it
  can chain before `or_insert`. Expect no `Occupied`/`Vacant`, `or_default`,
  `or_insert_with_key` or moving the value out. `get_or_insert(k, v)` is still
  available as a shorter form.
* Replace `cloned()` and `copied()` with an explicit `map` that clones
  or dereferences.

## Summary

* `Vec<T>` grows with `push`, sorts with `sort` and borrows with `iter`.
* `String` is UTF-8; `len()` is bytes, `char_count()` is characters, `trim()`
  borrows.
* `HashMap<K, V>` is in the prelude; `get_or_insert` is the insertion idiom,
  `entry` returns a borrowed `Entry` (bound before use), values may store shared
  references since 2.8.0, and iteration order is unspecified.
* `iter`/`iter_mut`/`into_iter` plus adapters and a terminal form a pipeline.
* `filter` predicates take references; `sum` needs dereferenced items.
* Missing adapters and APIs are listed rather than emulated silently.

## Exercises

1. Count word frequencies from a paragraph read with `read_line`. Sort the keys
   before printing.
2. Build a `Vec<i64>` of squares for the odd numbers below 20 using `filter` and
   `map`. Then compute the sum with `fold` instead of `sum`.
3. Store `(String, i64)` pairs in a vector, sort it, and print the first three
   entries. (Hint: sorting tuples is not supported; sort a key vector.)
4. Rewrite the counting loop with `contains_key` and `get_mut` instead of
   `get_or_insert`. Which version reads better?

Next: [7. Packages, modules and the command line](07-packages-modules-and-cli.md).
