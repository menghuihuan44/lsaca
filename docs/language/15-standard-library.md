# Standard library

Version 2.0 moved the standard library out of the compiler into a normal lsaca
crate named `std`, version 2.1.0 expanded its surface and aligned it with
Rust, and version 2.2.0 adds the `From` trait, `Error::source` and borrowed
lookups (see the [standard library reference](../stdlib/README.md)). The crate
root re-exports the prelude with `pub use`, so unqualified names are in scope in
every module of every crate without an import, whether or not the program uses
`mod` or a package; the modules can also be named with `std::…` paths. Since
version 2.1.0 a qualified path resolves for functions, constructors and
associated items (`std::fs::read_to_string`,
`std::collections::HashMap::new()`, `std::io::ErrorKind::NotFound`), and
`use std::…` imports of those items work (`use std::error::Error;`). Qualified
type names in type position report `E0412` (`let m:
std::collections::HashMap<i64, i64>`), and a trait impl needs an import plus a
single identifier because trait paths in impl blocks are `E0001`; the
[reference](../stdlib/README.md) records these known gaps.
Builtin generic types are `Vec<T>`, `HashMap<K, V>`, `Option<T>`,
`Result<T, E>`, `Rc<T>` and `Box<T>`; `String`, `char` and the scalar types are
non-generic. The prelude also provides the generic functions behind the
iterator adapters (see [Iterators](19-iterators.md)); those are ordinary public
items of the `std` crate. This page describes the language-level library
behaviour of the current release; the API of each module is documented in the
[standard library reference](../stdlib/README.md).

The 2.1.0 changes you meet on every page are: a bare integer literal defaults
to `i32` and lengths, indices, counts and capacities are `usize`; standard-
library text parameters take `&str`, and a string literal in a `&str` position
is a static slice that allocates nothing; concatenation is `String + &str`;
`parse` is typed and returns `ParseIntError`/`ParseFloatError`; the new
`Option`, `Result`, iterator, `str` and `char` methods are available;
`time` gains `Duration`, `Instant`, `SystemTime` and `unix_epoch()`, `env` gains
`VarError`, `net` gains `Shutdown`, `math` gains the floating-point constants,
and the file and metadata APIs return integer-sized values. The 1.5–2.0
sections below still describe the unchanged core.

The 2.2.0 changes you meet here are: `std::core` provides the `From` trait, so
`?` converts an error with `impl From<Found> for Expected` when one exists (see
[From and ?](30-from-try.md)); `std::error::Error` gains a default `source`
method; and borrowed access arrives — `HashMap::get`/`get_mut` take `&K` and
return references, and `Vec` and slices gain `get_mut`, `first_mut` and
`last_mut`. Version 2.3.0 completed borrowing iteration: `Vec::iter` yields
`&T` without consuming the vector, `Vec::iter_mut` yields `&mut T`,
`Vec::into_iter` is the consuming iterator, slices and `HashMap` iterate by
borrow, and the `rev` and `flat_map` adapters are implemented. Version 2.4.0 adds the
`HashMap` entry idioms, fills out the `HashSet`/`BTreeSet`/`BTreeMap`/
`VecDeque`/`BinaryHeap` surfaces (see [Collections beyond
HashMap](#collections-beyond-hashmap)), and adds the iterator terminal
adapters, `process::Command` and UDP sockets described in their sections.
Version 2.5.0 adds the C-facing modules `std::ptr`, `std::cstring`, `std::cstr`
and `std::mem`, the raw-pointer and `MaybeUninit` APIs, and `String::as_ptr`
and `Vec::as_ptr`/`as_mut_ptr`; the unsafe contract behind them is in
[Unsafe code and C FFI](32-unsafe-and-ffi.md).
Arrays, loop labels and reference fields are language features rather than
library surface;
they are documented in [Arrays](27-arrays.md), [Loop labels](28-loop-labels.md)
and [Lifetimes](29-lifetimes.md).

The page is organised by builtin: formatting first, because every example in the
documentation uses it, then `String`, `Vec`, iterators, `HashMap`, `Option`
(including its combinators), `Result` (including its combinators and the `?`
operator), `Rc`, `Box`, the free functions and finally the panic and exit-code
rules. Version 2.0 also adds the unsized slice types and `dyn` trait objects:
`&[T]`, `&mut [T]`, `&str` and `&mut str` are documented in [Slices and
str](26-slices-and-str.md), and `dyn Trait` in [Trait
objects](25-trait-objects.md).

## The std crate in 2.5

The library source lives in `stdlib/src/` as one crate of ordinary lsaca code.
It is embedded into the compiler at build time and parsed with a reserved
`SourceMap` base, so a diagnostic or a panic inside the library is reported as
`std/vec.ls:line:column`. The crate uses the same language as user code; only
the `extern fn` intrinsics declared in it are implemented by code generation.
Version 2.4.0 adds `HashMap::get_or_insert` and `get_or_insert_with`,
constructors and accessors on the other collections, the `min` and `max`
iterator terminals, `process::Command` and the UDP surface of `std::net`.
Version 2.5.0 adds `ptr`, `cstring`, `cstr` and `mem`; these modules expose
raw pointers and C text explicitly, so their unsafe operations are marked at
the API boundary rather than hidden behind a safe wrapper. The module pages
describe each addition.

| Module | Page | Status |
| --- | --- | --- |
| `std::core` (`Option`, `Result`, `Iterator`) | [core](../stdlib/core.md) | migrated; 2.1.0 adds the new `Option`/`Result` combinators and iterator methods; 2.2.0 adds the `From` trait |
| `std::ptr` | [ptr](../stdlib/ptr.md) | 2.5.0: `null`/`null_mut`, safe `is_null`/`addr`, unsafe `add`/`sub` and pointer dereference |
| `std::mem` | [mem](../stdlib/mem.md) | 2.5.0: `MaybeUninit<T>` with `uninit`, `write`, `as_mut_ptr` and unsafe `assume_init` |
| `std::cstring` | [cstring](../stdlib/cstring.md) | 2.5.0: `CString` (`new`, `as_ptr`, `into_raw` and unsafe `from_raw`) |
| `std::cstr` | [cstr](../stdlib/cstr.md) | 2.5.0: `CStr` (unsafe `from_ptr`, `len`, `to_str`) |
| `std::string` | [string](../stdlib/string.md) | migrated; `&str` parameters, the typed `parse` surface and the `String` forwarders for the `str` methods |
| `std::char` | [char](../stdlib/char.md) | ASCII classification methods; 2.1.0 adds `is_ascii`, the `to_ascii_*` conversions and `to_digit`; 2.3.0 adds Unicode 16.0.0 classification and case mapping |
| `std::vec` | [vec](../stdlib/vec.md) | migrated; `sort`, `as_slice` and `as_mut_slice` implemented; 2.1.0 adds `truncate`, `swap` and `contains`; 2.2.0 adds the borrowed accessors `get_mut`, `first_mut` and `last_mut`; 2.3.0 adds `iter`, `iter_mut` and `into_iter` |
| `std::iter` | [iter](../stdlib/iter.md) | migrated; 2.1.0 adds `zip`, `chain`, `filter_map`, `take_while`, `skip_while`, `step_by`, `position`, `last`, `nth`, `reduce`, `product`, `inspect` and `for_each`; 2.3.0 adds borrowed vector and slice iterators, `VecIterMut`, `into_iter`, `rev` and `flat_map`; 2.4.0 adds `min`/`max` and widens `product` |
| `std::fmt` | [fmt](../stdlib/fmt.md) | compiler-implemented |
| `std::math` | [math](../stdlib/math.md) | migrated; `abs`/`min`/`max` remain compiler builtins; 2.1.0 adds the `f64` constants |
| `std::collections` | [collections](../stdlib/collections/README.md) | `HashMap` migrated; `HashSet`, `BTreeSet`, `BTreeMap`, `VecDeque` and `BinaryHeap` implemented; 2.1.0 follows the `usize` and `&str` rules; 2.2.0 makes `HashMap::get`/`get_mut` borrow the key and return a reference; 2.3.0 adds borrowed `HashMap` iteration, `HashMap::from` and `HashSet::from` |
| `std::io` | [io](../stdlib/io.md) | error types, `File` and stream handles implemented; 2.1.0 adds `Error::new`/`other` and the integer-shaped read/write/seek results (the `io::Result<T>` alias is not implemented); v2.3 adds the `Read`, `Write`, `Seek` and `BufRead` traits, `BufReader`, `BufWriter` and `File::read_to_string` |
| `std::fs` | [fs](../stdlib/fs.md) | path, directory and metadata API implemented; 2.1.0 returns `u64` sizes and `SystemTime` modification times; v2.3 adds `Path`, `PathBuf`, `read_dir_entries`, `DirEntry` and `ReadDir` |
| `std::net` | [net](../stdlib/net.md) | implemented: plain TCP and UDP; 2.1.0 adds `Shutdown`; 2.4.0 adds `SocketAddr`, `UdpSocket` and UDP datagrams |
| `std::time` | [time](../stdlib/time.md) | implemented; 2.1.0 adds `Duration`, `Instant`, `SystemTime`, `unix_epoch()` and `sleep` |
| `std::env` | [env](../stdlib/env.md) | implemented; 2.1.0 changes `var` to `Result<String, VarError>` |
| `std::process` | [process](../stdlib/process.md) | `args` and `exit` implemented; 2.4.0 adds `Command`, `ExitStatus` and `Output` for child processes |
| `std::error` | [error](../stdlib/error.md) | the `Error` trait implemented with a default `source` method (2.2.0); 2.1.0 adds the `io::Error` and parse-error implementations |

"Migrated from 1.7" means the surface described in this chapter is unchanged but
the implementation now lives in the `std` crate. "Implemented" names what the
current release provides; each module page lists it separately from recent
additions and from APIs that remain unimplemented. The pages document the
current surface, and the version that introduced an addition is called out
explicitly. The whole library is versioned with the compiler and cannot be
replaced by a user package: the package name `std` is reserved.

## Formatting and printing

### The formatting macros

| Macro | Output | Trailing newline |
| --- | --- | --- |
| `print!(fmt, args…)` | stdout | no |
| `println!(fmt, args…)` | stdout | yes |
| `eprint!(fmt, args…)` | stderr | no |
| `eprintln!(fmt, args…)` | stderr | yes |
| `format!(fmt, args…)` | returns a `String` | — |
| `panic!(fmt, args…)` | aborts with a panic message | — |

A format string is a `String` literal containing replacement fields. `{}` prints
the argument with `Display`; `{:?}` prints it with `Debug`. `{` and `}` are
escaped by doubling them.

```ls
fn main() {
    println!("hello, world");
    eprintln!("this goes to stderr");
    print!("no newline");
    print!(" then more\n");
    let line = format!("{} + {} = {}", 1, 2, 1 + 2);
    println!("{}", line);
    println!("a literal {{brace}} and a value {}", 5);
}
```

Output:
```text
hello, world
no newline then more
1 + 2 = 3
a literal {brace} and a value 5
```

The number of replacement fields must equal the number of arguments, and the
arguments must line up with the field specifiers.

### Format specifier grammar

A replacement field is:

```text
{ [[fill] align] [sign] ['0'] [width] ['.' precision] ['?'] }
```

| Component | Values | Applies to | Meaning |
| --- | --- | --- | --- |
| fill | one character | any | padding character, default space |
| align | `<` `>` `^` | any | left, right, center |
| sign | `+` | signed integers, floats | always print a sign |
| `0` | flag | numeric types only | zero padding, needs a width |
| width | integer ≤ 10000 | any | minimum width, counted in characters |
| precision | `.N`, N ≤ 10000 | floats and `String` only | digits after the point / chars kept |
| `?` | flag | any | use Debug formatting inside the field |

Defaults: strings and booleans align left, numbers align right; padding uses
spaces; floats print with the shortest representation that round-trips, and
precision rounds like C's `printf` (round-half-even on exact ties).

A `char` accepts fill, alignment and width like a string (one column per
character); precision, the `+` sign and the `0` flag are rejected for it with
`E0001`. `{:?}` prints a quoted character literal, and `{}` writes the
character's UTF-8 encoding (see [Characters and
Unicode](22-characters-and-unicode.md)).

```ls
fn main() {
    println!("[{:>8}]", "lsaca");
    println!("[{:<8}]", "lsaca");
    println!("[{:^8}]", "lsaca");
    println!("[{:*>8}]", "lsaca");

    println!("[{:5}]", "ab");
    println!("[{:5}]", 42);
    println!("[{:?}]", "hi");
    println!("[{:>6?}]", "hi");
}
```

Output:
```text
[   lsaca]
[lsaca   ]
[ lsaca  ]
[***lsaca]
[ab   ]
[   42]
["hi"]
[  "hi"]
```

### Width, fill and alignment

For numbers the width is the minimum number of characters of the formatted
value, including a sign. Zero padding inserts zeros between the sign and the
digits when `0` is used with a width; when `0` is combined with an explicit fill
character, the fill character pads the whole formatted string including the sign.

```ls
fn main() {
    println!("[{:04}]", 7);
    println!("[{:04}]", -7);
    println!("[{:08.2}]", 3.14159);
    println!("[{:+}] [{:+}] [{:+}]", 42, -7, 0);
    println!("[{:+05}] [{:+05}]", 5, -5);
    println!("[{:0>8}]", -42);
    println!("[{:0<8}]", 42);
}
```

Output:
```text
[0007]
[-007]
[00003.14]
[+42] [-7] [+0]
[+0005] [-0005]
[00000-42]
[42000000]
```

Width counts **characters**, not bytes, so non-ASCII text lines up:

```ls
fn main() {
    println!("[{:^6}]", "你好");
    println!("[{:>8}]", "héllo");
}
```

Output:
```text
[  你好  ]
[   héllo]
```

### Precision

Precision has meaning only for floats and strings; using it on an integer,
boolean or other type is a compile error (`E0001`). For floats it is the number
of digits after the decimal point; for strings it is the maximum number of
characters kept, counted in characters.

```ls
fn main() {
    println!("[{:.2}]", 3.14159);
    println!("[{:.0}]", 2.5);
    println!("[{:.0}]", 3.5);
    println!("[{:.1}]", 2.25);
    println!("[{:.3}]", "lsaca");
    println!("[{:.2}]", "你好世界");
    println!("[{:8.3}]", 3.5);
    println!("[{:.2}]", 1.0 / 0.0);
}
```

Output:
```text
[3.14]
[2]
[4]
[2.2]
[lsa]
[你好]
[   3.500]
[inf]
```

### Debug formatting

`{:?}` prints strings with quotes and escapes, and is identical to `Display` for
scalars. For composites it prints the same structural form as `Display`, but
strings nested inside composites are always quoted. Since 1.6.0 string and
character `Debug` output follows Rust's `escape_debug`: control characters,
format characters and other non-printable code points are written as
`\u{...}`, while printable non-ASCII text is kept as UTF-8. A `char` prints as
a quoted character literal:

```ls
fn main() {
    println!("{:?} {}", "hi", "hi");
    println!("{:?}", vec!["a", String::from("b")]);
    println!("{:?}", Some("x"));
    println!("{:?}", (String::from("q"), 1));
}
```

Output:
```text
"hi" hi
["a", "b"]
Some("x")
("q", 1)
```

```ls
fn main() {
    println!("{:?}", "café");
    println!("{:?}", "a\tb\u{1}");
    println!("{:?}", 'é');
    println!("{:?}", '\n');
}
```

Output:

```text
"café"
"a\tb\u{1}"
'é'
'\n'
```

Width applies before the value is quoted, so the padding surrounds the whole
quoted string. Precision and the `?` flag cannot be combined.

### Formatting errors

All formatting mistakes are compile-time errors (`E0001`): unsupported
specifiers, a wrong number of arguments, a precision on a non-float/string, a
sign on an unsigned integer, or a zero flag on a non-numeric type.

```ls,compile-fail
fn main() {
    println!("{:q}", 1);
}
```

Error:

```text
error[E0001]: unsupported format specifier '{:q}' in format string
  --> example-08.ls:2:14
   |
 2 |     println!("{:q}", 1);
   |              ^^^^^^

lsaca: example-08.ls: could not compile example-08.ls due to previous error(s)
```

```ls,compile-fail
fn main() {
    println!("{} {}", 1);
}
```

Error:

```text
error[E0001]: 2 format argument(s) required, but 1 were supplied
  --> example-09.ls:2:5
   |
 2 |     println!("{} {}", 1);
   |     ^^^^^^^^^^^^^^^^^^^^

lsaca: example-09.ls: could not compile example-09.ls due to previous error(s)
```

```ls,compile-fail
fn main() {
    println!("{:.2}", 5);
}
```

Error:

```text
error[E0001]: precision is only supported for floats and strings
  --> example-10.ls:2:23
   |
 2 |     println!("{:.2}", 5);
   |                       ^

lsaca: example-10.ls: could not compile example-10.ls due to previous error(s)
```

```ls,compile-fail
fn main() {
    println!("{:04}", "ab");
}
```

Error:

```text
error[E0001]: the '0' flag is only supported for numeric values
  --> example-11.ls:2:23
   |
 2 |     println!("{:04}", "ab");
   |                       ^^^^

lsaca: example-11.ls: could not compile example-11.ls due to previous error(s)
```

Named arguments (`{name}`) and positional indices (`{0}`) are not supported:
the arguments are consumed left to right in field order. There is no `{:#x}`
alternate formatting, no width/alignment from an argument, and no code to print
an integer in another base — write a helper function if you need one.

## Types at a glance

| Builtin | Created with | Treated by ORC as |
| --- | --- | --- |
| `String` | literal, `String::from` | move-only refcounted buffer; `.clone()` copies the text; always valid UTF-8 (1.6.0) |
| `char` | character literal, `as` cast | `Copy` scalar; no ORC participation |
| `Vec<T>` | `vec![…]`, `Vec::new()` | move-only refcounted buffer; `.clone()` copies the elements |
| `Option<T>` | `Some(v)`, `None` | handle if `T` is a handle |
| `Result<T, E>` | `Ok(v)`, `Err(e)` | handle if payload is a handle |
| `Rc<T>` | `Rc::new(v)` | refcounted shared cell |
| `Box<T>` | `Box::new(v)` | move-only owned box; `.clone()` deep-copies the value |
| `HashMap<K, V>` | `HashMap::new()` | move-only table that owns its keys and values |

Version 2.0 adds the pointer-sized scalars `isize` and `usize`, which behave
like the other integer types, and the unsized types `dyn Trait`, `[T]` and
`str`, which can only appear behind `Box`, `Rc`, `&` or `&mut`: `Box<dyn
Trait>` and `Rc<dyn Trait>` are an owned box and a shared cell whose payload is
a trait object, while `&dyn Trait`, `&[T]` and `&str` are non-owning fat
references and `&mut` variants are their mutable forms. See [Trait
objects](25-trait-objects.md) and [Slices and str](26-slices-and-str.md).

Since 2.1.0 a bare integer literal is `i32` and the length and capacity values,
the indices and the counts of these types are `usize`: `String::len`, `Vec::len`,
`Vec::with_capacity`, every index parameter, and the counts returned by iterators.
A `usize` value prints, compares and hashes like any other integer.

## String

A `String` is an owned UTF-8 string. A string literal has type `String` by
default, but in a `&str` position it is emitted as a static slice without
allocating (see [Slices and str](26-slices-and-str.md)); `String::from` takes
an owned `String` (a literal is one), and `String::from_str` builds a fresh
owned string from a `&str`. Concatenation is `String + &str` and
`String += &str`; see [Operators](07-operators.md#strings-concatenation-and-comparison).
Since 1.6.0 every `String` value is guaranteed valid UTF-8. The methods below
split into the byte-oriented API (`len`, `find`, `substring` and the other
byte-indexed operations) and the character-oriented API (`char_count`, `chars`,
`char_at`, `is_char_boundary`, `push(char)`, `pop`, `String::from_char`). In
2.1.0 every length, offset, count and index is a `usize`, the read-only text
parameters are `&str`, and every `str` method is also available as a `String`
method (the `String` receiver forwards to the `str` implementation).

| Method | Signature (informal) | Description |
| --- | --- | --- |
| `len` | `→ usize` | length in **bytes**, not characters |
| `is_empty` | `→ bool` | true when the byte length is 0 |
| `push_str` | `(text: &str)` | appends text, mutating in place |
| `clear` | `()` | removes all contents |
| `contains` | `(needle: &str) → bool` | substring test |
| `starts_with` | `(prefix: &str) → bool` | prefix test |
| `ends_with` | `(suffix: &str) → bool` | suffix test |
| `find` | `(needle: &str) → Option<usize>` | byte index of the first occurrence |
| `replace` | `(from: &str, to: &str) → String` | replaces every occurrence, returns a new string |
| `to_uppercase` | `→ String` | Unicode default uppercasing (can change the character count) |
| `to_lowercase` | `→ String` | Unicode default lowercasing |
| `trim` | `→ String` | strips leading/trailing Unicode whitespace |
| `trim_start` / `trim_end` | `→ String` | strips leading / trailing Unicode whitespace (added in 2.1.0) |
| `split` | `(separator: &str) → Vec<String>` | splits on every occurrence |
| `split_whitespace` / `lines` | `→ Vec<String>` | splits on runs of whitespace / on line breaks (added in 2.1.0) |
| `substring` | `(start: usize, len: usize) → String` | byte-based slice; panics unless both boundaries are character boundaries |
| `repeat` | `(n: usize) → String` | concatenates `n` copies |
| `parse_i64` | `→ Result<i64, ParseIntError>` | decimal integer parse (error type since 2.1.0) |
| `parse_f64` | `→ Result<f64, ParseFloatError>` | decimal float parse (error type since 2.1.0) |
| `parse<T>` | `→ Result<T, …>` | generic parse: `ParseIntError` for integer `T`, `ParseFloatError` for float `T` (added in 2.1.0) |
| `char_count` | `→ usize` | number of Unicode scalar values |
| `chars` | `→ Vec<char>` | every scalar value, in order (eager) |
| `char_at` | `(i: usize) → Option<char>` | the `i`-th scalar value; `None` when out of range |
| `is_char_boundary` | `(i: usize) → bool` | whether byte index `i` starts a character |
| `push` | `(c: char)` | appends one character, mutating in place |
| `pop` | `→ Option<char>` | removes and returns the last character |
| `String::from_char` | `(c: char) → String` | a new one-character string |



Because the byte-oriented methods use byte offsets, `len` of a non-ASCII string
is larger than its character count and `find` returns a byte offset; the
character-oriented methods count scalar values instead. Keep this in mind when
slicing:

```ls
fn main() {
    let text = String::from("héllo");
    println!("{} {} {}", text.len(), "hello".len(), text.char_count());
    println!("{}", text.substring(1, 3));
    println!("{}", text.to_uppercase());
}
```

Output:
```text
6 5 5
él
HÉLLO
```

`to_uppercase` and `to_lowercase` implement the Unicode default case mappings,
so they can change the number of characters (`"ß".to_uppercase()` is `"SS"`).
`trim` removes Unicode whitespace, including U+00A0 and U+3000. `substring`
keeps its byte offsets and byte length but panics when a boundary falls inside
a character; the exact messages are in the panic table below. See
[Characters and Unicode](22-characters-and-unicode.md) for a full treatment.

### Character-oriented methods

The character-oriented methods return or consume `char` values and never split
a character. `chars()` is eager and returns a fresh `Vec<char>`:

```ls
fn main() {
    let mut text = String::from("héllo");
    println!("{} {}", text.len(), text.char_count());
    println!("{:?}", text.chars());
    println!("{:?} {:?}", text.char_at(1), text.char_at(9));
    text.push('!');
    println!("{} {:?}", text, text.pop());
    let single: String = String::from_char('ñ');
    println!("{} {}", single, single.len());
}
```

Output:

```text
6 5
['h', 'é', 'l', 'l', 'o']
Some('é') None
héllo! Some('!')
ñ 2
```

A tour of the remaining methods:

```ls
fn main() {
    let mut text = String::from("  hello world  ");
    let trimmed = text.trim();
    println!("[{}]", trimmed);
    println!("{} {} {}", trimmed.contains("lo wo"), trimmed.starts_with("hello"), trimmed.ends_with("world"));
    println!("{:?}", trimmed.find("world"));
    println!("{}", trimmed.replace("world", "lsaca"));

    println!("{:?}", trimmed.split(" ").len());
    println!("{:?}", trimmed.split(" "));

    let mut built = String::from("ab");
    built.push_str("cd");
    println!("{} {}", built, built.is_empty());
    built.clear();
    println!("[{}] {}", built, built.is_empty());

    println!("{}", "ab".repeat(3));
    println!("{}", "[]".repeat(0));
}
```

Output:
```text
[hello world]
true true true
Some(6)
hello lsaca
2
["hello", "world"]
abcd false
[] true
ababab
```

Parsing returns a typed `Result`. `parse_i64` returns
`Result<i64, ParseIntError>` and `parse_f64` returns
`Result<f64, ParseFloatError>`; the generic form `parse::<T>()` takes its target
type from the turbofish and accepts `i64` and `f64` in the current release (other numeric
target types are rejected with `E0107`). The error values implement
`error::Error`, whose `message()` method returns the diagnostic text:

```ls
fn main() {
    println!("{:?}", "42".parse_i64());
    println!("{:?}", "-17".parse_i64());
    println!("{:?}", "2.5".parse_f64());
    println!("{:?}", "42".parse::<i64>());
    println!("{:?}", "2.5".parse::<f64>());
    println!("{}", "4x2".parse_i64().err().unwrap().message());
    println!("{}", "nope".parse_f64().err().unwrap().message());
}
```

Output:
```text
Ok(42)
Ok(-17)
Ok(2.5)
Ok(42)
Ok(2.5)
invalid digit found in string
invalid float literal
```

Parsing is strict: no leading or trailing whitespace, no suffixes, no hex. A
successful parse returns `Ok(value)`; a failure returns `Err(e)` where
`e.message()` is `"invalid digit found in string"` or `"invalid float literal"`.
Printing the error with `{:?}` shows the error struct (`ParseIntError { internal: () }`
and `ParseFloatError { internal: () }`), so print `message()` for users.

## Vec

A `Vec<T>` is a growable array. Elements are stored contiguously and the vector
is a move-only value type: assigning it or passing it by value moves it, and
`.clone()` produces an independent copy. Create one with `Vec::new()`, with the
`vec![…]` macro, or with `Vec::with_capacity(n)` when you already know roughly
how large the vector will grow:

```ls
fn main() {
    let explicit: Vec<i64> = Vec::new();
    let literal = vec![1, 2, 3];
    let repeated = vec![7; 4];
    let typed: Vec<String> = vec![];
    let mut reserved: Vec<i64> = Vec::with_capacity(8);
    reserved.push(5);
    println!("{} {} {} {} {}", explicit.len(), literal.len(), repeated.len(), typed.len(), reserved.len());
}
```

Output:
```text
0 3 4 0 1
```

`Vec::new()` needs type context: annotate the binding or use the turbofish
`Vec::<i64>::new()`. The `vec![…]` macro builds a vector from elements or from
`vec![value; count]`. `Vec::with_capacity(n)` reserves room for at least `n`
elements without changing the length; the language has no `capacity()` method,
so the reservation is only observable as avoided reallocations.

| Method | Description |
| --- | --- |
| `len` / `is_empty` | number of elements / emptiness |
| `Vec::with_capacity(n)` | creates a vector with room reserved for at least `n` elements |
| `push(v)` | appends a value |
| `pop()` | removes and returns the last element as `Option<T>` |
| `insert(i, v)` | inserts at index `i`, shifting later elements right |
| `remove(i)` | removes and returns the element at `i`, shifting later elements left |
| `clear()` | removes all elements |
| `first()` / `last()` | first/last element as `Option<T>` |
| `get(i)` | element at `i` as `Option<T>`, or `None` for an out-of-range index |
| `get_mut(i)` | mutable borrow of the element at `i` as `Option<&mut T>` (added in 2.2.0) |
| `first_mut()` / `last_mut()` | mutable borrow of the first/last element as `Option<&mut T>` (added in 2.2.0) |
| `extend(other)` | appends all elements of another vector |
| `truncate(n)` | keeps only the first `n` elements, dropping the rest (added in 2.1.0) |
| `swap(i, j)` | exchanges the elements at two indices (added in 2.1.0) |
| `contains(v)` | true when some element equals `v`; takes `&T` (added in 2.1.0) |
| `sort()` | sorts the elements in place, ascending |
| `as_slice()` / `as_mut_slice()` | borrows all elements as `&[T]` / `&mut [T]` |
| `reverse()` | reverses in place |
| `v[i]` | element copy; **panics** when `i` is out of bounds |
| `v[i] = value` | replaces an element; panics when out of bounds |

`get` is the non-panicking accessor: it returns `None` instead of panicking.
Indexing returns a **copy** of the element, so mutating the result does not
change the vector; assign through the index to modify it.

`get_mut`, `first_mut` and `last_mut` return `Option<&mut T>`. A `match` or
`if let` can use the call directly as its scrutinee; the mutable borrow lasts for
the whole match, and assigning through the bound reference modifies the element
in place. The same three accessors exist on the slice type `[T]`.

```ls
fn main() {
    let mut numbers: Vec<i64> = Vec::new();
    numbers.push(10);
    numbers.push(20);
    numbers.push(30);
    numbers.insert(1, 15);
    println!("{:?}", numbers);
    println!("{:?} {:?}", numbers.first(), numbers.last());
    println!("{:?} {:?}", numbers.get(2), numbers.get(99));

    let popped = numbers.pop();
    println!("{:?} {:?}", popped, numbers);
    println!("{}", numbers.remove(0));
    println!("{:?}", numbers);

    numbers.reverse();
    for extra in 0..2 {
        numbers.push(100 * (extra + 1));
    }
    println!("{:?}", numbers);

    let more = vec![7, 8];
    numbers.extend(more);
    println!("{:?}", numbers);

    numbers[0] = 99;
    println!("{}", numbers[0]);
    println!("{} {}", numbers.len(), numbers.is_empty());
    numbers.clear();
    println!("{} {:?}", numbers.len(), numbers);
}
```

Output:
```text
[10, 15, 20, 30]
Some(10) Some(30)
Some(20) None
Some(30) [10, 15, 20]
10
[15, 20]
[20, 15, 100, 200]
[20, 15, 100, 200, 7, 8]
99
6 false
0 []
```

Because indexing is checked, an out-of-range index panics at runtime with the
length and the index in the message:

```ls,panic
fn main() {
    let values = vec![1, 2, 3];
    println!("{}", values[5]);
}
```

Panic:

```text
thread 'main' panicked at example-18.ls:3:20:
index out of bounds: the len is 3 but the index is 5
```

`get` is the safe alternative when the index comes from data; write through `v[i] = value` when you know the index is in range. A
vector whose element type is itself a handle (`Vec<Vec<i64>>`, `Vec<String>`,
`Vec<Rc<T>>`, `Vec<Box<T>>`) works; nested `Vec` display is structural.

## Iterators

Version 1.5 introduced lazy iterators. Version 2.3.0 completes the
borrowing surface: `values.iter()` borrows a vector and yields `&T`,
`values.iter_mut()` borrows it mutably and yields `&mut T`, and
`values.into_iter()` consumes it and yields `T`. A `for` loop borrows directly
when it iterates a reference: `for value in &values` is the loop form of
`.iter()`, and `for value in &mut values` is the loop form of `.iter_mut()`.
Slices (`&[T]` and `&mut [T]`) and `HashMap` iterate by borrow through the
same adapter pipeline. Adapters such as `map`, `filter`, `take`, `skip`,
`enumerate`, `rev` and `flat_map` build new iterators; terminal operations such
as `collect`, `sum`, `count`, `fold`, `any`, `all` and `find` consume the
iterator and produce a value. Version 2.4.0 adds the `min` and `max` terminals
and widens `product` to eight numeric item types.

| Item | Description |
| --- | --- |
| `.iter()` | borrows a `Vec<T>` or `&[T]` and yields `&T`; the collection stays usable |
| `.iter_mut()` | borrows a `Vec<T>` or `&mut [T]` mutably and yields `&mut T`; needs a mutable binding |
| `.into_iter()` | consumes a `Vec<T>` and yields `T` |
| `map(f)` | applies `f: Fn(T) -> U`, producing `U` values |
| `filter(p)` | keeps values for which `p: Fn(&T) -> bool` returns true |
| `take(n)` / `skip(n)` | first `n` values / all but the first `n` values; `n` is a `usize` |
| `enumerate()` | yields `(usize, T)` index/value pairs; over `.iter()` that is `(usize, &T)` |
| `zip(other)` | pairs the values of two iterators (added in 2.1.0) |
| `chain(other)` | yields this iterator's values, then the other's (added in 2.1.0) |
| `filter_map(f)` | applies `f: Fn(T) -> Option<U>` and yields the `Some` values (added in 2.1.0) |
| `take_while(p)` / `skip_while(p)` | yields while `p: Fn(&T) -> bool` is true / drops while it is true (added in 2.1.0) |
| `step_by(n)` | yields every `n`-th value, starting with the first; `n` is a `usize` (added in 2.1.0) |
| `rev()` | yields the remaining values in reverse; buffers them on first use (2.3.0) |
| `flat_map(f)` | applies `f: Fn(T) -> I` and yields the values of every `I` (a `Vec` or iterator) in order (2.3.0) |
| `collect()` | collects into a `Vec<T>`; the target type must be known. Since 2.7.0 borrowed items can be collected too: `Vec<&T>` is accepted and adopts the iterator's loan |
| `fold(init, f)` | folds with `f: Fn(U, T) -> U` |
| `count()` / `sum()` | number of values (`usize`) / sum of numbers (`i32`, `i64`, `usize` or `f64`) |
| `product()` | product of the numbers (`i32`, `i64`, `u32`, `u64`, `isize`, `usize`, `f32` or `f64`) |
| `min()` / `max()` | smallest / largest number, as `Option<T>`; empty gives `None`; ties keep the first minimum / last maximum (2.4.0) |
| `any(p)` / `all(p)` | short-circuit boolean tests with `p: Fn(&T) -> bool` |
| `find(p)` | first value satisfying `p`, as `Option<T>` |
| `position(p)` | `Option<usize>` of the first value satisfying `p` |
| `last()` | the final value, as `Option<T>` |
| `nth(n)` | `Option<T>` at zero-based position `n` (`usize`) |
| `reduce(f)` | `Option<T>`: like `fold` without an initial value |
| `inspect(f)` / `for_each(f)` | trace each value (`f: Fn(&T)`) / consume each value (`f: Fn(T)`) |

Version 2.4.0 provides the full adapter set: the original adapters (`map`,
`filter`, `take`, `skip`, `enumerate`), the adapters added in 2.1.0 (`zip`,
`chain`, `filter_map`, `take_while`, `skip_while` and `step_by`), the
borrowing constructors (`iter`, `iter_mut`, `into_iter`), `rev` and
`flat_map`, and the terminals `collect`, `fold`, `count`, `sum`, `product`,
`min`, `max`, `any`, `all`, `find`, `position`, `last`, `nth`, `reduce`,
`inspect` and `for_each` (see [iter](../stdlib/iter.md)).

`sum` dispatches on the iterator item type: `i32`, `i64`, `usize` and `f64`
items are supported, and any other item type is `E0277`. `product`, `min` and
`max` accept the wider numeric set `i32`, `i64`, `u32`, `u64`, `isize`,
`usize`, `f32` and `f64`. A borrowed vector has item type `&T`, so map to
owned values first. An unannotated integer vector has `i32` items, so
`vec![1, 2, 3].iter().map(|value| *value).sum()` sums `i32` values.

```ls
fn main() {
    let values: Vec<i64> = vec![1, 2, 3, 4, 5, 6];
    let even_squares: Vec<i64> = values
        .iter()
        .map(|value| *value)
        .filter(|value| *value % 2 == 0)
        .map(|value| value * value)
        .collect();
    println!("{:?}", even_squares);
}
```

Output:
```text
[4, 16, 36]
```

Full details, user-defined iterators and the exact rules are on
[Iterators](19-iterators.md).

## HashMap

A `HashMap` is a builtin map from keys to values added in 1.5. Keys are limited
to `i64`, `u64`, `isize`, `usize`, `bool`, `String` and `char` (character keys
since 1.6.0, the pointer-sized integer keys since 2.0.0). The list is exhaustive:
`i32` and the narrower integer types are not key types in the current release, so a map with
an `i32` key is rejected with `E0277` — use `i64`. Values may be any value type.
Since 2.2.0 `get` and `get_mut` borrow the key and return a reference to the
living value, so no clone is needed; the other lookups still take the key by
value. Since 2.3.0 the map also iterates by borrow: `map.iter()` yields
`(&K, &V)`, `map.keys()` yields `&K`, `map.values()` yields `&V`,
`for (key, value) in &map` is the borrowed loop, and
`HashMap::from(Vec<(K, V)>)` builds a map from owned pairs. Version 2.4.0 adds
`get_or_insert(key, default)` and `get_or_insert_with(key, f)`, which return
`&mut V` and insert only when the key is absent; the lazy form takes
`fn() -> V` and calls it only on the absent path. The language has no generic
methods, so that function type is concrete: a named function or a closure with
the signature `fn() -> V` fits. Closures capture by value, so a capturing
closure sees a snapshot of its captures, not live variables; since 2.7.0 a
captured shared reference still points at the live value it borrows. Both entry idioms
look the entry up again after an insert, because growing the table rehashes it;
the returned reference comes from that fresh lookup. Iteration does not clone
entries or consume the map. A map is move-only and owns its keys and
values; `.clone()` produces an independent copy when the key and value types
are cloneable. Since 1.6.0 the implementation is a Swiss-Table-style
open-addressed table with a deterministic, non-cryptographic 64-bit hash. The
printed order is the internal slot order, which is not insertion order and is
not a language guarantee; content equality ignores order.

```ls
fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();
    counts.insert(String::from("a"), 1);
    counts.insert(String::from("b"), 2);
    counts.insert(String::from("a"), 3);
    let key = String::from("a");
    println!("{:?}", counts.get(&key));
    println!("{} {}", counts.len(), counts.contains_key(String::from("b")));
}
```

Output:
```text
Some(3)
2 true
```

| Method | Description |
| --- | --- |
| `HashMap::new()` | creates an empty map; type arguments come from context or the turbofish |
| `HashMap::from(pairs)` | builds a map from `Vec<(K, V)>`; a repeated key keeps the last value (2.3.0) |
| `insert(key, value)` | moves both in, returns the previous value |
| `get(&key)` | returns `Option<&V>`, a borrowed view of the stored value (2.2.0) |
| `get_mut(&key)` | returns `Option<&mut V>`, a mutable borrowed view; the map binding must be `mut` (2.2.0) |
| `get_or_insert(key, default)` | moves the key and default; inserts the default when absent and returns `&mut V` (2.4.0) |
| `get_or_insert_with(key, f)` | moves the key; calls `f: fn() -> V` only when absent and returns `&mut V` (2.4.0) |
| `get_with(key, f)` | copies the key, applies `f: Fn(&V) -> U` to the stored value, returns `Option<U>` |
| `contains_key(key)` | true when the key is present |
| `remove(key)` | removes the entry, returns `Option<V>` |
| `len()` / `is_empty()` | number of entries / emptiness |
| `clear()` | removes every entry |
| `iter()` | borrows the map and yields `(&K, &V)` without cloning (2.3.0) |
| `keys()` / `values()` | borrow the map and yield `&K` / `&V` without cloning (2.3.0) |

`get` and `get_mut` borrow the key, so pass `&key`; `insert`, `contains_key`,
`remove`, `get_with` and the two `get_or_insert` forms take the key by value.
Borrowed iteration is the supported `for` form:

```ls
fn main() {
    let ages: HashMap<String, i64> = HashMap::from(vec![
        (String::from("ana"), 30),
        (String::from("bo"), 25),
    ]);
    let mut total: i64 = 0;
    let mut key_chars: i64 = 0;
    for (key, value) in &ages {
        total += *value;
        key_chars += key.len() as i64;
    }
    for value in ages.values() {
        total += 0 * *value;
    }
    println!("{} {} {}", ages.len(), total, key_chars);
}
```

Output:
```text
2 55 5
```

Full details, ownership rules and limitations are on [HashMap](20-hashmap.md).

## Collections beyond HashMap

The other containers live in `std::collections` and are ordinary value types
written in lsaca. Version 2.4.0 fills out their constructors and accessors:

| Type | Surface added or completed in 2.4.0 | Order |
| --- | --- | --- |
| `HashSet<T>` | `extend(Vec<T>)`; `from` and set algebra already existed | insertion order |
| `BTreeSet<T>` | `from(Vec<T>)`, `to_vec()`; `first`/`last` return the smallest/largest value | ascending |
| `BTreeMap<K, V>` | `from(Vec<(K, V)>)`, `get_mut(K)`, `first_key()`, `last_key()`, `to_vec()` | ascending key order |
| `VecDeque<T>` | `with_capacity(usize)`, `from(Vec<T>)`, `get_mut(usize)`, `front()`, `back()`, `to_vec()` | front to back |
| `BinaryHeap<T>` | `from(Vec<T>)`, `to_vec()`; `pop`/`peek` return the largest value | internal heap order, not sorted |

Set elements and ordered-map keys are the ordered scalar types (integers,
`char` and `String`); `HashSet` accepts the same keys as `HashMap`. The
`BTree*` containers keep a sorted vector and scan it with linear comparisons,
so lookups are linear; `VecDeque` and `BinaryHeap` use a vector as well.
`BTreeMap::get_mut` returns a reference into the map and therefore keeps it
borrowed; the other `BTreeMap` accessors clone because the storage is private.
None of these containers supports a borrowing iterator or a `for` loop yet:
`elements()`, `to_vec()`, `keys()` and `values()` return cloned `Vec`s.
`BinaryHeap::to_vec` returns the heap's internal storage order, not a sorted
sequence; call `pop` repeatedly when the values are needed from largest to
smallest. See
the [collections reference](../stdlib/collections/README.md) for the full
per-type surfaces and caveats.

## Option

`Option<T>` is `Some(value)` or `None`. It is the return type used by `find`,
`get`, `first`, `last`, `pop`, `read_line` and several other builtins.

| Method | Description |
| --- | --- |
| `is_some()` / `is_none()` | tests for the variant |
| `unwrap()` | returns the value, panics on `None` |
| `unwrap_or(default)` | returns the value or the default |
| `expect(message)` | returns the value, panics with the message on `None`; `message` is a `&str` |
| `map(f)` | applies `f` to the value: `Some(f(v))`, or `None` |
| `map_or(default, f)` | applies `f` to the value, or returns `default` |
| `and_then(f)` | chains a function that itself returns an `Option` |
| `filter(pred)` | keeps `Some(v)` only when `pred(v)` is `true`, else `None` |
| `ok_or(err)` | converts to `Result<T, E>`: `Ok(v)` or `Err(err)` |
| `or(other)` | returns the option when it is `Some`, otherwise `other` (added in 2.1.0) |
| `xor(other)` | `Some` only when exactly one of the two options holds a value (added in 2.1.0) |
| `map_or_else(default_fn, f)` | applies `f` to the value, or calls `default_fn` (2.3.0) |
| `or_else(f)` | returns the option when it is `Some`, otherwise calls `f` (2.3.0) |
| `ok_or_else(f)` | converts to `Result`, building the error with `f` (2.3.0) |
| `unwrap_or_else(f)` | returns the value or calls `f` for the default (2.3.0) |
| `is_some_and(pred)` / `is_none_or(pred)` | predicate tests that handle the absent variant (2.3.0) |
| `and(other)` | returns `other` when this option is `Some` (2.3.0) |

```ls
fn main() {
    let some: Option<i64> = Some(42);
    let none: Option<i64> = None;
    println!("{} {} {} {}", some.is_some(), some.is_none(), none.is_some(), none.is_none());
    println!("{} {}", some.unwrap(), none.unwrap_or(0));
    println!("{}", none.unwrap_or(7));
    println!("{}", some.expect("must be there"));

    let values = vec![1, 2, 3];
    println!("{}", values.get(1).unwrap_or(-1));
    println!("{}", values.get(9).unwrap_or(-1));
}
```

Output:
```text
true false false true
42 0
7
42
2
-1
```

### Option combinators

The combinators transform an `Option` without unwrapping it by hand:

```ls
fn main() {
    let some: Option<i64> = Some(21);
    let none: Option<i64> = None;

    println!("{:?}", some.map(|n| n * 2));
    println!("{}", none.map(|n| n * 2).unwrap_or(-1));
    println!("{}", none.map_or(7, |n| n + 1));
    println!("{} {}", some.filter(|n| *n > 10).is_some(), some.filter(|n| *n > 100).is_none());

    match none.ok_or(String::from("missing")) {
        Ok(value) => println!("ok {}", value),
        Err(message) => println!("err {}", message),
    }

    println!("{:?}", some.and_then(|n| if n > 0 { Some(n / 3) } else { None }));
}
```

Output:
```text
Some(42)
-1
7
true true
err missing
Some(7)
```

`map` and `map_or` transform the payload, `and_then` chains a computation that
may fail again, `filter` turns `Some` into `None` when a predicate fails, and
`ok_or` lifts an `Option` into a `Result`. The combinators are ordinary
function calls, so their arguments are evaluated eagerly: the `default` of
`map_or` and the error of `ok_or` are computed even when the `Option` is
`Some`. A plain function item can be passed where a closure is expected, for
example `some.map(double)`.

Printing an `Option` shows its structure: `Some(42)` or `None`. Access the
payload with `match`/`if let`/`unwrap`; since 1.5.0 `==` compares `Option`
payloads structurally.
`unwrap`, `expect` and `unwrap_or` consume the `Option`, so clone it first if
the payload is move-only and the original is needed afterwards.

## Result

`Result<T, E>` is `Ok(value)` or `Err(error)`. It is used by `parse_i64`,
`parse_f64`, `read_file` and `write_file`. A `Result` holding a move-only
payload (`String`, `Vec`, `Rc`, `Box`) is move-only too; `.clone()` produces an
independent copy of both variants, so `good.clone().unwrap()` and
`bad.clone().unwrap_or(0)` consume the clone and leave the original usable.

| Method | Description |
| --- | --- |
| `is_ok()` / `is_err()` | tests for the variant |
| `unwrap()` | returns the value, panics on `Err` |
| `unwrap_or(default)` | returns the value or the default |
| `expect(message)` | returns the value, panics with the message on `Err`; `message` is a `&str` |
| `ok()` | converts to `Option<T>`, discarding the error |
| `err()` | converts to `Option<E>`, discarding the value |
| `unwrap_err()` | returns the error, panics on `Ok` (added in 2.1.0) |
| `map(f)` | applies `f` to the `Ok` value: `Ok(f(v))` or the original `Err` |
| `map_err(f)` | applies `f` to the `Err` value: `Err(f(e))` or the original `Ok` |
| `and_then(f)` | chains a function that itself returns a `Result` |
| `map_or(default, f)` | applies `f` to the `Ok` value, or returns `default` (2.3.0) |
| `map_or_else(err_fn, f)` | applies `f` to `Ok`, or calls `err_fn` (2.3.0) |
| `or(other)` / `or_else(f)` | returns the result when `Ok`, otherwise the other value or `f` (2.3.0) |
| `is_ok_and(pred)` / `is_err_and(pred)` | predicate tests on the variant (2.3.0) |
| `inspect(f)` / `inspect_err(f)` | observe the value or error and return the receiver (2.3.0) |
| `unwrap_or_else(f)` | returns the value or calls `f` for the default (2.3.0) |

```ls
fn main() {
    let good: Result<i64, String> = Ok(10);
    let bad: Result<i64, String> = Err(String::from("boom"));
    println!("{} {} {} {}", good.is_ok(), good.is_err(), bad.is_ok(), bad.is_err());
    println!("{}", good.unwrap());

    let bad_default: Result<i64, String> = Err(String::from("boom"));
    println!("{}", bad_default.unwrap_or(0));

    let good_expect: Result<i64, String> = Ok(10);
    println!("{}", good_expect.expect("must be ok"));

    println!("{:?}", bad.clone().ok());
    println!("{:?}", bad.clone().err());
}
```

Output:
```text
true false false true
10
0
10
None
Some("boom")
```

### Result combinators

`map` transforms the success value, `map_err` transforms the error, and
`and_then` chains another fallible step:

```ls
fn double(n: i64) -> i64 {
    n * 2
}

fn main() {
    let good: Result<i64, String> = Ok(5);
    let bad: Result<i64, String> = Err(String::from("boom"));

    println!("{}", good.clone().map(double).unwrap());
    println!("{:?}", bad.clone().map_err(|e| e + "!"));
    println!("{:?}", good.clone().and_then(|n| if n > 0 { Ok(n + 1) } else { Err(String::from("negative")) }));
    println!("{:?}", bad.clone().map(double));
}
```

Output:
```text
10
Err("boom!")
Ok(6)
Err("boom")
```

`Result::map` leaves an `Err` untouched and `Result::map_err` leaves an `Ok`
untouched. `Result` has `map_or` and `map_or_else` since 2.3.0; match on the result, or use
`map`/`map_err`/`and_then`, e.g. `result.map(|v| v + 1).unwrap_or(0)`.
Error values are not modified by `map`, so the error type of `good.map(double)`
stays `String`.

Like `Option`, `Result` compares structurally with `==` since 1.5.0; match on
it to handle the variants.

## Error propagation with `?`

The postfix `?` operator is the concise way to propagate failure. It applies to
an `Option<T>` or a `Result<T, E>`:

* on `Some(v)` or `Ok(v)` it evaluates to `v`;
* on `None` it returns `None` from the enclosing function;
* on `Err(e)` it returns `Err(e)` from the enclosing function.

The enclosing function must return the same kind of value: `?` on an `Option`
requires the function to return an `Option`, and `?` on a `Result` requires the
function to return a `Result`. `Result` error types must match exactly: `?`
does **not** convert error types (there is no `From` conversion), so
`Result<T, String>` cannot propagate an `Err(MyError)`.

```ls
fn half(n: i64) -> Option<i64> {
    if n % 2 == 0 {
        Some(n / 2)
    } else {
        None
    }
}

fn quarter(n: i64) -> Option<i64> {
    let h = half(n)?;
    Some(h / 2)
}

fn main() {
    println!("{:?}", quarter(12));
    println!("{:?}", quarter(10));
    println!("{:?}", quarter(7));
}
```

Output:
```text
Some(3)
Some(2)
None
```

`quarter` reads as "unwrap `half(n)` or return `None`". The operator is
postfix and binds tighter than any binary operator: `half(n)? + 1` is
`(half(n)?) + 1`. The operand is evaluated exactly once:

```ls
fn first_with_count(values: Vec<i64>, counter: Rc<i64>) -> Option<i64> {
    counter.set(counter.get() + 1);
    values.first()
}

fn pick(values: Vec<i64>, counter: Rc<i64>) -> Option<i64> {
    let value = first_with_count(values, counter)?;
    Some(value)
}

fn main() {
    let counter = Rc::new(0i64);
    let empty: Vec<i64> = Vec::new();
    println!("{:?}", pick(empty, counter.clone()));
    println!("{}", counter.get());
}
```

Output:
```text
None
1
```

Only one call is recorded even though the operand fails: `?` desugars to a
`match` on the operand value, not to a re-evaluation. Attach `?` to any
expression — a call, a method call, a variable, or a block-like expression such
as `if`/`else`, `match` or a plain block (1.5.0 accepts these; 1.4.0 did not).
Wrapping a block-like operand in parentheses usually reads better:
`let value = (if ok { Ok(1) } else { Err(String::from("e")) })?;`.

The same works for `Result`; an error early-return keeps its type:

```ls
fn parse_pair(a: String, b: String) -> Result<i64, ParseIntError> {
    let x = a.parse_i64()?;
    let y = b.parse_i64()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", parse_pair(String::from("20"), String::from("22")));
    println!("{}", parse_pair(String::from("20"), String::from("x")).is_err());
}
```

Output:
```text
Ok(42)
true
```

A method may use `?` on its receiver data, as long as the method itself returns
an `Option` or `Result`:

```ls
struct Bag {
    values: Vec<i64>,
}

impl Bag {
    fn first_plus(&self) -> Option<i64> {
        let first = self.values.first()?;
        Some(first + 1)
    }
}

fn main() {
    let bag = Bag { values: vec![4, 5] };
    println!("{:?}", bag.first_plus());

    let empty = Bag { values: Vec::new() };
    println!("{:?}", empty.first_plus());
}
```

Output:
```text
Some(5)
None
```

The `?` operator cannot be used everywhere:

* **`main` returns `()`**, so `?` cannot appear in `main` itself; catch the
  error with `match`/`if let`, or move the fallible work into a helper function
  that returns `Option`/`Result`.
* **Closures** must declare (or otherwise fix) an `Option`/`Result` return
  type before `?` can be used inside; annotate the closure's return type or
  give it a `fn` type through a `let` binding.
* **Constant initializers** cannot use `?` because the operator performs an
  early return.
* The operand must be an `Option` or `Result`; other types are rejected.

These rules produce clear front-end errors:

```ls,compile-fail
fn main() {
    let value: Option<i64> = Some(1);
    let inner = value?;
    println!("{}", inner);
}
```

Error:

```text
error[E0277]: the ? operator can only be used in a function that returns Option, but this function returns ()
  --> example-30.ls:3:17
   |
 3 |     let inner = value?;
   |                 ^^^^^^
   = note: propagate the value with an explicit match, or change the function to return Option

lsaca: example-30.ls: could not compile example-30.ls due to previous error(s)
```

```ls,compile-fail
fn number() -> Option<i64> {
    let value: i64 = 42;
    let inner = value?;
    Some(inner)
}

fn main() {}
```

Error:

```text
error[E0277]: the ? operator can only be applied to Option or Result values, but found i64
  --> example-31.ls:3:17
   |
 3 |     let inner = value?;
   |                 ^^^^^^
   = note: the ? operator propagates None or Err out of the enclosing function

lsaca: example-31.ls: could not compile example-31.ls due to previous error(s)
```

```ls,compile-fail
fn convert() -> Result<i64, String> {
    let other: Result<i64, i64> = Err(1);
    let value = other?;
    Ok(value)
}

fn main() {}
```

Error:

```text
error[E0308]: the ? operator cannot convert error types: expected String, found i64
  --> example-32.ls:3:17
   |
 3 |     let value = other?;
   |                 ^^^^^^
   = note: the ? operator requires the error types to match, or an impl From<Found> for Expected; implement From or use map_err

lsaca: example-32.ls: could not compile example-32.ls due to previous error(s)
```

```ls,compile-fail
fn main() {
    let bad = |value: Option<i64>| {
        let inner = value?;
        Some(inner)
    };
    println!("{:?}", bad(Some(1)));
}
```

Error:

```text
error[E0277]: the ? operator requires the enclosing closure to declare an Option return type
  --> example-33.ls:3:21
   |
 3 |         let inner = value?;
   |                     ^^^^^^
   = note: add an explicit return type such as -> Option<i64> to this closure

lsaca: example-33.ls: could not compile example-33.ls due to previous error(s)
```

```ls,compile-fail
const VALUE: i64 = 1?;

fn main() {
    println!("{}", VALUE);
}
```

Error:

```text
error[E0015]: the ? operator is not allowed in a constant initializer
  --> example-34.ls:1:20
   |
 1 | const VALUE: i64 = 1?;
   |                    ^^

error[E0015]: constant initializer must be a constant expression
  --> example-34.ls:1:20
   |
 1 | const VALUE: i64 = 1?;
   |                    ^^

lsaca: example-34.ls: could not compile example-34.ls due to previous error(s)
```

A closure can use `?` when its return type is known, for example through a
`fn` type annotation on the binding:

```ls
fn main() {
    let parse: fn(Option<i64>) -> Option<i64> = |value| {
        let inner = value?;
        Some(inner + 1)
    };
    println!("{:?} {:?}", parse(Some(1)), parse(None));
}
```

Output:
```text
Some(2) None
```

## Rc

`Rc<T>` is a shared, reference-counted cell. All handle copies see the same
payload; `get` reads it and `set` writes it, without needing the handle to be
`mut`. Equality between `Rc` values is identity, and the cell may contain a
cycle through another `Rc` — see [Memory model](05-memory-model.md#rct-shared-mutable-cells)
for the full model and the cycle collector.

| Function | Description |
| --- | --- |
| `Rc::new(v)` | creates a cell |
| `rc.get()` | reads the payload (copy) |
| `rc.set(v)` | replaces the payload, visible through every handle |
| `rc.strong_count()` | number of handles to this cell |

```ls
fn main() {
    let a = Rc::new(5);
    let b = a.clone();
    println!("{} {} {}", a.get(), b.get(), a.strong_count());
    b.set(9);
    println!("{} {} {}", a.get(), b.get(), a == b);

    let other = Rc::new(9);
    println!("{} {}", a == other, a.strong_count());
}
```

Output:
```text
5 5 2
9 9 true
false 2
```

`Rc` display shows the wrapper: `Rc(9)`.

## Box

`Box<T>` is an owned heap value with **value semantics**: every copy deep-copies
the payload, unlike `Rc`. It is the builtin type for recursive data structures
such as lists and trees. Equality is structural (compares payloads) and
formatting shows the payload directly.

| Function | Description |
| --- | --- |
| `Box::new(v)` | allocates an owning box |
| `boxed.get()` | reads the payload (copy) |
| `boxed.set(v)` | replaces the payload |

```ls
fn main() {
    let boxed = Box::new(20);
    let copy = Box::new(20);
    println!("{} {}", boxed.get(), boxed == copy);

    let mut changed = boxed.clone();
    changed.set(30);
    println!("{} {}", boxed.get(), changed.get());

    let text = Box::new(String::from("hi"));
    println!("{} {:?}", text, text);
}
```

Output:
```text
20 true
20 30
hi "hi"
```

The classic recursive structure — `Option<Box<Node>>` — is a linked list:

```ls
struct Node {
    value: i64,
    next: Option<Box<Node>>,
}

fn sum(node: Option<Box<Node>>) -> i64 {
    match node {
        Some(boxed) => {
            let inner = boxed.get();
            inner.value + sum(inner.next.clone())
        }
        None => 0,
    }
}

fn main() {
    let mut head: Option<Box<Node>> = None;
    for value in 1..=5 {
        head = Some(Box::new(Node { value, next: head }));
    }
    println!("{}", sum(head));
}
```

Output:
```text
15
```

Cloning a `Box` deep-copies the payload, so a box stored in a struct field is
independent after the struct is cloned. Boxes compose with `Vec` and `Rc`:
`Vec<Box<String>>`, `Rc<Box<Node>>` and `Box<Vec<i64>>` all work.

## Free functions

These are the legacy prelude helpers; they are items of the `std` crate root and
stay in scope for every program. The richer per-module APIs — `std::io`,
`std::fs`, `std::net`, `std::time`, `std::env` and `std::process` — are
documented in the [standard library reference](../stdlib/README.md), which marks
each item with the release that added it. The `fs` functions and the
`read_file`/`write_file` helpers take `&str` paths and contents; `io` has
`io::Result`, `io::Error::new`/`other` and integer-sized `read`/`write`/`seek`.
Version 2.3 added `Path`, `PathBuf` and `read_dir_entries` to `fs`, and the
`Read`, `Write`, `Seek` and `BufRead` traits with `BufReader` and `BufWriter`
to `io`. Version 2.4 adds `process::Command` and the UDP surface
(`SocketAddr`, `UdpSocket`) of `std::net`; the module pages give the full
signatures. `read_file`/`write_file` keep their `&str` signatures.

### I/O and process

| Function | Signature | Description |
| --- | --- | --- |
| `read_line()` | `→ Option<String>` | one line from stdin, newline stripped; `None` at EOF |
| `args()` | `→ Vec<String>` | command-line arguments after the program name |
| `exit(code)` | `(i32)` | terminates immediately with the exit code |
| `read_file(path)` | `(&str) → Result<String, String>` | reads a file as UTF-8; invalid bytes become `Err` |
| `write_file(path, contents)` | `(&str, &str) → Result<(), String>` | writes a text file |

`read_line` returns lines without the trailing newline and `None` once the input
is exhausted, so a read loop is naturally `while let Some(line) = read_line()`:

```ls,stdin=alpha|beta|gamma
fn main() {
    let mut n = 0;
    while let Some(line) = read_line() {
        n += 1;
        println!("{}: {}", n, line);
    }
    println!("eof after {}", n);
}
```

Output:
```text
1: alpha
2: beta
3: gamma
eof after 3
```

`args` excludes the program name, so the first user argument is index 0. The
expected fence attribute passes two arguments `alpha` and `beta`:

```ls,args=alpha,beta
fn main() {
    let all = args();
    println!("{}", all.len());
    if all.len() > 0 {
        println!("{}", all[0]);
    }
    if all.len() > 1 {
        println!("{}", all[1]);
    }
}
```

Output:
```text
2
alpha
beta
```

`exit` stops the process immediately with the given status; nothing after the
call runs and destructors/leak reports are skipped:

```ls,exit=3
fn main() {
    println!("before");
    exit(3);
    println!("never printed");
}
```

Output:
```text
before
```

`read_line` validates input: bytes that are not valid UTF-8 make it panic with
`stream did not contain valid UTF-8` (exit code 101), and there is no lossy
variant. `args` likewise panics with `arguments contain invalid UTF-8` when an
argument is not valid UTF-8.

File I/O reports failures through `Result` instead of panicking. `read_file`
reads a file as UTF-8 into a `String`; a file whose bytes are not valid UTF-8
gives `Err("stream did not contain valid UTF-8")`. `write_file` returns `Ok(())`
on success:

```ls
fn main() {
    let written = write_file("note.txt", "hello file");
    println!("{}", written.is_ok());

    let read = read_file("note.txt");
    println!("{}", read.is_ok());
    if let Ok(text) = read {
        println!("{}", text);
    }

    let missing = read_file("does-not-exist.txt");
    println!("{}", missing.is_err());
}
```

Output:
```text
true
true
hello file
true
```

### Child processes

Version 2.4.0 adds `std::process::Command` for running one external program
without a shell. The program and every argument are passed as one exact argument
vector; there is no quoting, wildcard expansion or variable substitution. The
builder methods mutate the command and return nothing:

| API | Signature | Meaning |
| --- | --- | --- |
| `Command::new` | `(String) -> Command` | creates a builder for the program |
| `arg` | `(&mut self, String)` | appends one argument |
| `args` | `(&mut self, Vec<String>)` | appends every argument in order |
| `current_dir` | `(&mut self, String)` | sets the working directory; the empty string inherits the parent's |
| `status` | `(&self) -> Result<ExitStatus, Error>` | runs with inherited standard streams and waits |
| `output` | `(&self) -> Result<Output, Error>` | runs, captures stdout and stderr, and waits |
| `ExitStatus::code` | `(&self) -> i32` | the child exit code; POSIX signals report `128 + signal` |
| `ExitStatus::success` | `(&self) -> bool` | true when the code is zero |
| `Output::status` | `(&self) -> ExitStatus` | the child status |
| `Output::stdout` / `stderr` | `(&self) -> String` | the captured text; invalid UTF-8 becomes `?` |

A non-zero child status is not an error: both calls return `Ok` with the
`ExitStatus`, and `Err` means the child could not be started. The error type is
[`io::Error`](../stdlib/io.md). See [process](../stdlib/process.md) for the
cross-platform notes and the limits (no `spawn`, pipes or asynchronous mode).

### Networking

`std::net` provides blocking TCP and, since 2.4.0, UDP. Socket methods take
address text of the form `"host:port"`; IPv6 hosts are bracketed as
`"[::1]:80"`. Failures are [`io::Error`](../stdlib/io.md) values.

| API | Signature | Meaning |
| --- | --- | --- |
| `TcpListener::bind` | `(&str) -> Result<TcpListener, Error>` | binds and starts listening |
| `TcpListener::accept` | `(&self) -> Result<TcpStream, Error>` | waits for the next connection |
| `TcpStream::connect` | `(&str) -> Result<TcpStream, Error>` | opens a connection |
| `TcpStream::read` / `write` | `(&mut self, &mut [u8]) -> Result<usize, Error>` / `(&mut self, &[u8]) -> Result<usize, Error>` | byte I/O; `read` returns `0` at end of stream |
| `TcpStream::set_timeout` | `(&self, i64) -> Result<(), Error>` | read/write timeout in milliseconds; `0` disables |
| `TcpStream::shutdown` | `(&self, Shutdown) -> Result<(), Error>` | shuts down read, write or both |
| `SocketAddr::parse` | `(&str) -> Result<SocketAddr, Error>` | parses `IP:port`; a host name is rejected, and no DNS lookup happens |
| `SocketAddr::ip` / `port` | `(&self) -> String` / `(&self) -> i64` | the parsed address parts |
| `UdpSocket::bind` | `(&str) -> Result<UdpSocket, Error>` | binds a local UDP address; port `0` is ephemeral |
| `UdpSocket::send_to` | `(&self, &[u8], &str) -> Result<usize, Error>` | sends one datagram |
| `UdpSocket::recv_from` | `(&mut self, i64) -> Result<Option<(Vec<u8>, String)>, Error>` | receives one datagram and its peer; a timeout is `Ok(None)` |
| `UdpSocket::set_timeout` / `close` | `(&self, i64)` / `(&mut self)` | receive timeout / close, idempotently |
| `TcpListener::local_port`, `UdpSocket::local_port` | `(&self) -> i64` | the bound port |

There is no TLS, no Unix-domain socket API, no nonblocking mode, no listener
iterator and no asynchronous I/O. See [net](../stdlib/net.md) for the complete
surface, including the `handle` accessors and the drop behaviour.

### Math

| Function | Signature | Description |
| --- | --- | --- |
| `sqrt(x)` | `f64 → f64` | square root |
| `abs(x)` | integers or `f64` | absolute value |
| `min(a, b)` / `max(a, b)` | integers or `f64` | smaller/larger value |
| `pow(a, b)` | `(f64, f64) → f64` | `a` raised to `b` |
| `floor(x)` / `ceil(x)` / `round(x)` | `f64 → f64` | rounding |
| `sin(x)` `cos(x)` `tan(x)` | `f64 → f64` | trigonometry |
| `ln(x)` / `log10(x)` / `exp(x)` | `f64 → f64` | natural log, base-10 log, exponential |
| `PI` `E` `TAU` … | `f64` constants | Rust-compatible floating-point constants (added in 2.1.0): `PI`, `E`, `TAU`, `SQRT_2`, `FRAC_1_SQRT_2`, `FRAC_1_PI`, `FRAC_2_PI`, `FRAC_2_SQRT_PI`, `LN_2`, `LN_10`, `LOG2_E`, `LOG10_E`, `PHI`, `FRAC_PI_2`, `FRAC_PI_3`, `FRAC_PI_4` |

`abs`, `min` and `max` accept integers as well as floats, but each call must be
consistent: mixing integer and float arguments is a type error. `pow` is
float-only — convert both arguments, e.g. `pow(2.0, 10.0)`.

```ls
fn main() {
    println!("{} {}", sqrt(2.0), sqrt(9.0));
    println!("{} {}", abs(-5), abs(-2.5));
    println!("{} {}", min(3, 7), max(2.5, 1.5));
    println!("{}", pow(2.0, 10.0));
    println!("{} {} {}", floor(3.7), ceil(3.2), round(2.5));
    println!("{} {} {}", sin(0.0), cos(0.0), tan(0.0));
    println!("{} {} {}", ln(1.0), log10(100.0), exp(0.0));
}
```

Output:
```text
1.4142135623730951 3
5 2.5
3 2.5
1024
3 4 3
0 1 0
0 2 1
```

A call with the wrong argument types is rejected by the type checker:

```ls,compile-fail
fn main() {
    println!("{}", pow(2, 10));
}
```

Error:

```text
error[E0308]: mismatched types
  --> example-44.ls:2:24
   |
 2 |     println!("{}", pow(2, 10));
   |                        ^
   = note: expected f64, found {integer}

error[E0308]: mismatched types
  --> example-44.ls:2:27
   |
 2 |     println!("{}", pow(2, 10));
   |                           ^^
   = note: expected f64, found {integer}

lsaca: example-44.ls: could not compile example-44.ls due to previous error(s)
```

## Assertion and vec macros

| Macro | Behavior |
| --- | --- |
| `assert!(condition)` | `condition` must be a `bool`; panics with `assertion failed` when it is false |
| `assert_eq!(left, right)` | panics when `left != right`; prints both operands |
| `assert_ne!(left, right)` | panics when `left == right`; prints both operands. Also accepts a message: `assert_ne!(left, right, "format", args…)` |
| `vec![…]` / `vec![value; count]` | builds a `Vec` |

`assert_eq!` and `assert_ne!` need `==` support for the operand type. Since 1.5
`==` is structural for every value type except function values: integers,
floats, booleans, `char`, `String`, `Box<T>`, references, `Vec`, `Option`,
`Result`, tuples, structs, enums and `HashMap` all compare, so the assertion
macros work on all of them; comparing function values is `E0369`.

`assert_ne!` also accepts an optional message: `assert_ne!(left, right,
"format", args…)` panics with the formatted message instead of the default
`left`/`right` report. The message form of `assert_ne!` is the only one in
2.2.0: `assert_eq!` and `assert!` take exactly the operands shown above.

The argument of `assert!` must be `bool`; `assert!(n)` for an integer `n` is a
type error (`E0308`). Write the comparison explicitly: `assert!(n > 0)`.

```ls
fn main() {
    assert!(1 + 1 == 2);
    assert_eq!(2 + 2, 4);
    assert_eq!(String::from("a"), String::from("a"));
    assert_ne!(2 + 2, 5, "math is broken: {}", 7);
    println!("assertions passed");
}
```

Output:
```text
assertions passed
```

## Panics

A panic aborts the program immediately. The runtime prints a two-part message to
stderr and exits with code `101`:

```text
thread 'main' panicked at <file>:<line>:<column>:
<message>
```

The location is the source location of the operation that panicked. Panics
unwind nothing and run no cleanup (the process exits; the operating system
reclaims memory).

```ls,panic
fn main() {
    let maybe: Option<i64> = None;
    println!("{}", maybe.unwrap());
}
```

Panic:

```text
thread 'main' panicked at example-46.ls:3:20:
called `Option::unwrap()` on a `None` value
```

```ls,panic
fn main() {
    panic!("explicit panic");
}
```

Panic:

```text
thread 'main' panicked at example-47.ls:2:5:
explicit panic
```

The panic conditions in the builtin library are:

| Operation | Message |
| --- | --- |
| `Option::unwrap` on `None` | `called Option::unwrap() on a None value` |
| `Option::expect` on `None` | the message passed to `expect` |
| `Result::unwrap` on `Err` | `called Result::unwrap() on an Err value` |
| `Result::expect` on `Err` | the message passed to `expect` |
| integer division by zero | `attempt to divide by zero` |
| integer remainder by zero | `attempt to calculate the remainder with a divisor of zero` |
| index out of bounds | `index out of bounds: the len is N but the index is M` |
| `substring` end past the string | `byte index N is out of bounds of <string>` with N = start + len |
| `substring` start inside a character | `byte index N is not a char boundary; it is inside C (bytes A..B) of <string>` |
| `substring` end inside a character | the same non-boundary message with N = start + len |
| `read_line` on invalid UTF-8 | `stream did not contain valid UTF-8` |
| `args` on invalid UTF-8 | `arguments contain invalid UTF-8` |
| checked integer overflow (Debug) | `attempt to add with overflow` (also subtract/multiply) |
| shift overflow (Debug) | `attempt to shift left with overflow` |
| `assert!(false)` | `assertion failed` |
| `assert_eq!` mismatch | `assertion left == right failed` plus `left:`/`right:` lines |
| `assert_ne!` mismatch | `assertion left != right failed` plus `left:`/`right:` lines |
| `assert_ne!` with a message | the formatted message |
| `panic!(message)` | the formatted message |

## Exit codes

A normal return from `main` exits with code `0`. `exit(code)` chooses an explicit
code. The compiler's own command-line exit codes are `0` success, `1` compile or
build error and `2` command-line usage error; panics inside the compiled program
produce `101`. See [Getting started](01-getting-started.md#exit-codes) for the
CLI contract.

Whatever the exit path — return from `main`, `exit` or a panic — the operating
system reclaims all memory. Cycles and leaked allocations only matter for the
leak report, which Debug builds print by default and other profiles print when
the compiler is invoked with `LSACA_DEBUG_RC=1`; see
[Memory model](05-memory-model.md#leak-tracking).

## What next

* The module-by-module API reference: [Standard library reference](../stdlib/README.md).
* How ownership, moves, Drop and ORC behave: [Memory model](05-memory-model.md).
* Lazy iterators in depth: [Iterators](19-iterators.md).
* Trait objects and dynamic dispatch: [Trait objects](25-trait-objects.md).
* Slices, `str` and string slicing: [Slices and str](26-slices-and-str.md).
* Hash maps in depth: [HashMap](20-hashmap.md).
* User-defined generic types: [Generics](17-generics.md).
* Formatting inside user types: [Structs, enums and impl](10-structs-enums-and-impl.md#printing-and-equality).
* Every known gap of this library: [Known limitations](limitations.md).

