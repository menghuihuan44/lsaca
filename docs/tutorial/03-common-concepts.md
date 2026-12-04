# 3. Common programming concepts

This chapter covers the parts of lsaca that feel like any other typed language:
variables, types, functions, branches, loops and arrays. It is a tour, not a
complete reference. The goal is to make the syntax automatic so that the next
chapter can spend its time on ownership.

## Variables and mutability

Bindings are immutable by default. Add `mut` when the value has to change:

```ls
fn main() {
    let answer = 42;
    let mut counter = 0;
    counter += 1;
    println!("answer = {}, counter = {}", answer, counter);
}
```

Output:

```text
answer = 42, counter = 1
```

If you try to assign to `answer`, the compiler rejects the program with
`E0596` and points at the binding. That is the same default as Rust, and it is
usually a feature: the declaration tells the reader whether to expect mutation.

A new `let` with the same name shadows the old binding. Shadowing is not
mutation, and it can change the type:

```ls
fn main() {
    let x = 5;
    let x = x + 1;
    {
        let x = x * 2;
        println!("inner x = {}", x);
    }
    println!("outer x = {}", x);
}
```

Output:

```text
inner x = 12
outer x = 6
```

The inner block has its own `x`. When the block ends, the outer `x` is visible
again. Shadowing is useful when a value passes through several representations
(text, then parsed number, then validated number) and none of the intermediate
names deserve to survive.

## Types

lsaca is statically typed. Most of the time the compiler infers the type from
the initializer and the way the value is used:

```ls
fn main() {
    let count: i32 = 3;
    let distance: f64 = 2.5;
    let total = count as f64 * distance;
    println!("total = {:.1}", total);
}
```

Output:

```text
total = 7.5
```

The scalar types are:

| Category | Types |
| --- | --- |
| Signed integers | `i8`, `i16`, `i32`, `i64`, `isize` |
| Unsigned integers | `u8`, `u16`, `u32`, `u64`, `usize` |
| Floating point | `f32`, `f64` |
| Boolean | `bool` |
| Character | `char`, a Unicode scalar value |
| Text | `String` (owned) and `&str` (borrowed) |
| Unit | `()`, the type of a function that returns nothing |

Integer literals default to `i32` and float literals to `f64`. Lengths, indices
and capacities are `usize`. There are no implicit numeric conversions: `i32` and
`i64` are different types, and `as` is the explicit bridge. That is also Rust's
rule, and it prevents a whole class of silent truncation bugs.

The owned-versus-borrowed text distinction is the one place where the surface
differs from Rust in a way you will notice immediately. A string literal is a
`String` by default in lsaca, and it becomes a static `&str` when the context
expects one. Chapter 4 explains what "owned" means and why the compiler can
choose.

## Functions

A function declares the types of its parameters and its return type:

```ls
fn add(a: i64, b: i64) -> i64 {
    a + b
}

fn classify(n: i32) -> String {
    if n < 0 {
        String::from("negative")
    } else if n == 0 {
        String::from("zero")
    } else {
        String::from("positive")
    }
}

fn main() {
    println!("{}", add(2, 3));
    for n in -1..=1 {
        println!("{} is {}", n, classify(n));
    }
}
```

Output:

```text
5
-1 is negative
0 is zero
1 is positive
```

The body of `add` is one expression, `a + b`, with no `return` and no
semicolon. lsaca is expression-oriented: the last expression of a block is its
value. An earlier `return` also works, but the idiomatic form omits it.

Every program needs a `main` function with no parameters and no return value.
Unlike Rust, `fn main() -> Result<(), E>` is not an accepted entry point yet;
return an exit code through `std::process::exit` instead. That is a
[known limitation](../language/limitations.md), not a design preference.

## Branches and loops

`if` is an expression, so it can produce a value:

```ls
fn main() {
    let a = 7;
    let b = 12;
    let larger = if a > b { a } else { b };
    println!("larger = {}", larger);
}
```

Output:

```text
larger = 12
```

All branches of an `if` used as a value must have the same type. A block that
ends with a semicolon has type `()`, which is why the two branches above contain
bare expressions.

`for` iterates over a range or a collection. `while` runs while a condition
holds. `loop` runs until a `break`, and it can produce a value:

```ls
fn main() {
    let mut sum = 0;
    for n in 1..=5 {
        sum += n;
    }

    let mut countdown = 3;
    while countdown > 0 {
        println!("{}", countdown);
        countdown -= 1;
    }

    let answer = loop {
        break 42;
    };
    println!("sum = {}, answer = {}", sum, answer);
}
```

Output:

```text
3
2
1
sum = 15, answer = 42
```

Ranges are half-open with `..` and inclusive with `..=`. A range used in a `for`
loop is evaluated lazily; it does not allocate a vector. Labels are supported
for nested loops:

```ls
fn main() {
    let mut found = 0;
    'outer: for row in 0..3 {
        for column in 0..3 {
            if row * column == 2 {
                found = row * 10 + column;
                break 'outer;
            }
        }
    }
    println!("found = {}", found);
}
```

Output:

```text
found = 12
```

The first pair whose product is 2 is row 1, column 2, so `found` is
`1 * 10 + 2`, or 12. The label lets `break` leave both loops at once instead of
running the remaining iterations of the outer loop.

Labels work on `loop`, `while` and `for`. A missing label, a missing colon or a
`break` to a label that is not in scope is a compile-time error.

## Arrays

A fixed-size array is written `[T; N]`:

```ls
fn main() {
    let values: [i64; 4] = [3, 8, 2, 9];
    let mut total = 0;
    for i in 0..values.len() {
        total += values[i];
    }
    println!("sum = {}, first = {}", total, values[0]);
}
```

Output:

```text
sum = 22, first = 3
```

The length is part of the type and is known at compile time. Indexing panics
when the index is out of bounds, like Rust. A `for` loop cannot iterate an array
by value yet; iterate the indices, or borrow the array as a slice. This is a
known gap: `for value in array` reports `E0277`. `Vec<T>`, covered in chapter 6,
is the growable alternative and does support by-value iteration.

## Arithmetic and overflow

`+`, `-`, `*`, `/` and `%` require both operands to have the same type. A debug
build panics on integer overflow, division by zero and a zero remainder divisor;
a release build (`-r`) uses wrapping arithmetic. Rust behaves the same way, and
the distinction is why benchmarks are normally run in release mode.

`as` performs the explicit numeric conversion. Converting an integer to a
narrower type truncates; converting a float to an integer truncates toward zero.
The rules are listed in the [operators reference](../language/07-operators.md).

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Immutable bindings | `let x = 1;` | `let x = 1;` | **Same.** |
| Mutation | `let mut x = 1;` | `let mut x = 1;` | **Same.** |
| Type inference | Inferred, annotated with `: T` | Inferred, annotated with `: T` | **Same.** |
| Numeric defaults | `i32` integer, `f64` float, `usize` for lengths | `i32`, `f64`, `usize` | **Same.** |
| Implicit numeric conversion | None; `as` is explicit | None; `as` is explicit | **Same.** |
| Expression-oriented blocks | Last expression is the value | Last expression is the value | **Same.** |
| `if` as an expression | Yes | Yes | **Same.** |
| `loop` with `break value` | Yes | Yes | **Same.** |
| Loop labels | `'outer: for ...` | `'outer: for ...` | **Same.** |
| Array type | `[T; N]`, fixed length | `[T; N]`, fixed length | **Same.** |
| Array iteration | `for x in array` moves the array | Only index-based iteration; `for x in array` is `E0277` | **Not implemented yet.** By-value array iteration needs the same iterator machinery as `Vec`; use indices or a slice until it lands. |
| `main` return type | `fn main() -> Result<(), E>` and `fn main() -> ExitCode` are accepted | `fn main()` only; call `std::process::exit` | **Not implemented yet.** The process exit path is fixed. |
| String literal type | `&'static str` | `String` by default, static `&str` when expected | **Design tradeoff.** The compiler picks the representation the context needs, which removes the `&str`/`String` dance from most beginner code. The cost is that the literal's type is context-dependent; chapter 4 shows where that matters. |
| Debug and release | `cargo build` / `cargo build --release` | `lsaca build` / `lsaca build -r` | **Tooling.** Same two modes, one command instead of Cargo. |
| Overflow | Panics in debug, wraps in release | Panics in debug, wraps in release | **Same.** |

One item needs emphasis because it changes how you read the rest of the
tutorial: in Rust, `"hello"` is always a borrowed `&'static str`. In lsaca it is
an owned `String` unless the context asks for a reference. Both avoid a
lifetime annotation in ordinary code, but the ownership consequences are
different, and chapter 4 makes them concrete.

### Migrating from Rust

* Keep the type and control-flow habits; only `for x in array` changes:
  iterate by index or over a slice until by-value array iteration lands.
* Treat a string literal as an owned `String` by default; annotate
  `&str` when a borrowed literal is required.
* `main` returns `()`; use `std::process::exit` for a failure code.

## Summary

* `let` is immutable; `mut` opts into mutation, and shadowing creates a new
  binding.
* Integers default to `i32`, floats to `f64`, lengths and indices are `usize`,
  and `as` is the only numeric conversion.
* Functions declare parameter and return types; the last expression is the
  return value.
* `if`, `loop` and blocks are expressions; `for` and `while` are statements.
* Arrays have a compile-time length and are indexed with `usize`; use a `Vec`
  when the length changes.
* Debug builds panic on overflow; release builds wrap.

## Exercises

1. Change the labelled-loop example to find the first pair whose product is 6.
   Which pair should it find, and what does `found` become?
2. Write `fn min_max(values: &[i64]) -> (i64, i64)` and call it with an array.
   Return a tuple.
3. Print a multiplication table with a nested `for` loop and aligned columns
   using format width, for example `{:>4}`.
4. Change the array example to use a `Vec<i64>` instead. Which line has to
   change, and why does `values.len()` still work?

Next: [4. Understanding ownership](04-understanding-ownership.md).
