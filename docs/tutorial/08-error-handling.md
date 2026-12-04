# 8. Error handling

Programs fail. A file is missing, a number is malformed, an index is out of
range. lsaca has no exceptions: it uses the same two values as Rust, `Option`
and `Result`, for failures a program can recover from, and a panic for the ones
it cannot. The vocabulary is familiar; the machinery behind `?` is smaller than
Rust's.

This chapter covers `Option`, `Result`, `?`, `From`, parse errors and panics.
The complete references are [From and the question mark](../language/30-from-try.md)
and [Error codes](../language/31-error-codes.md).

## Option: a value that may be missing

`Option<T>` is an enum with two variants: `Some(value)` and `None`. A function
that may not produce a value returns `Option` instead of a null pointer or a
sentinel. Matching forces the caller to handle both cases:

```ls
fn half(n: i64) -> Option<i64> {
    if n % 2 == 0 {
        Some(n / 2)
    } else {
        None
    }
}

fn main() {
    match half(10) {
        Some(value) => println!("half is {}", value),
        None => println!("not even"),
    }

    if let Some(value) = half(7) {
        println!("half is {}", value);
    } else {
        println!("not even");
    }

    println!("fallback {}", half(7).unwrap_or(-1));
}
```

Output:

```text
half is 5
not even
fallback -1
```

`if let` is the one-variant match, so it is the shortest way to run code only
when the value is present. `unwrap_or` supplies a default. The other common
methods are `is_some`, `is_none`, `map`, `map_or`, `and_then`, `filter`,
`ok_or` and `unwrap_or_else`. There is no null type and no implicit unwrapping:
an `Option<i64>` is not an `i64`, and arithmetic on it does not compile.

`unwrap` and `expect` also extract the value, but they panic on `None`.
`unwrap` is for cases where the absence is a bug, not an expected branch. The
panic section below shows the exact output.

## Result and parse errors

`Result<T, E>` is `Ok(value)` or `Err(error)`. Parsing text is the everyday
source of results. String has `parse_i64` and `parse_f64`; each returns a
`Result` whose error type describes that parser:

```ls
fn main() {
    let good = "42".parse_i64();
    match good {
        Ok(value) => println!("parsed {}", value),
        Err(error) => println!("failed: {}", error.message()),
    }

    let bad = "4x2".parse_i64();
    match bad {
        Ok(value) => println!("parsed {}", value),
        Err(error) => println!("failed: {}", error.message()),
    }

    let fallback = "17".parse_i64().unwrap_or(0);
    println!("fallback {}", fallback);
}
```

Output:

```text
parsed 42
failed: invalid digit found in string
fallback 17
```

`parse_i64` returns `Result<i64, ParseIntError>` and `parse_f64` returns
`Result<f64, ParseFloatError>`. Both error types have a `message()` method that
returns a printable description: `"invalid digit found in string"` for an
integer and `"invalid float literal"` for a float. The message is the whole
diagnosis; the parser does not report a character position or an error kind.
Debug formatting prints the error struct.

There is also a generic `parse::<T>()`, but in 2.5 it accepts only `i64` and
`f64`. If you need another numeric type, parse as `i64` and convert explicitly;
there is no `FromStr` trait to implement.

`Result` is a value, so it can be stored, returned, matched and printed. Its
methods mirror `Option`: `is_ok`, `is_err`, `map`, `map_err`, `and_then`,
`or_else`, `unwrap_or`, `ok` and `err`. `unwrap` panics on `Err`; on a parse
result that is usually not what you want.

## Propagating with the ? operator

Matching every result makes a function long. The `?` operator unwraps an `Ok`
or a `Some` and returns the error early:

```ls
fn sum_numbers(left: &str, right: &str) -> Result<i64, ParseIntError> {
    let a = left.parse_i64()?;
    let b = right.parse_i64()?;
    Ok(a + b)
}

fn main() {
    match sum_numbers("20", "22") {
        Ok(total) => println!("total {}", total),
        Err(error) => println!("failed: {}", error.message()),
    }

    match sum_numbers("20", "x") {
        Ok(total) => println!("total {}", total),
        Err(error) => println!("failed: {}", error.message()),
    }
}
```

Output:

```text
total 42
failed: invalid digit found in string
```

On a `Result`, `value?` is roughly:

```rust
match value {
    Ok(inner) => inner,
    Err(error) => return Err(From::from(error)),
}
```

The `From::from` call is the whole conversion story: `?` converts the error
only if an `impl From<FoundError> for ExpectedError` exists. If both sides
already use the same error type, no conversion is needed.

`?` works on `Option` as well, where it returns `None` early:

```ls
fn half(n: i64) -> Option<i64> {
    if n % 2 == 0 {
        Some(n / 2)
    } else {
        None
    }
}

fn quarter(n: i64) -> Option<i64> {
    let half = half(n)?;
    Some(half / 2)
}

fn main() {
    println!("{:?}", quarter(12));
    println!("{:?}", quarter(7));
}
```

Output:

```text
Some(3)
None
```

The enclosing function decides which kind is allowed. A `?` on a `Result`
inside a function that returns `Option` is a type error, and so is the reverse.
There is no automatic `Option`-to-`Result` conversion. The operand is evaluated
once, and `?` binds tighter than binary operators, so `a + b?` parses as
`a + (b?)`.

## Converting errors with From

A library function often has a smaller error type than the program that calls
it. `From` is the bridge:

```ls
struct AppError {
    message: String,
}

impl From<ParseIntError> for AppError {
    fn from(value: ParseIntError) -> AppError {
        AppError { message: value.message() }
    }
}

fn parse_port(text: &str) -> Result<i64, AppError> {
    let port = text.parse_i64()?;
    if port > 65535 {
        return Err(AppError { message: String::from("port out of range") });
    }
    Ok(port)
}

fn main() {
    match parse_port("8080") {
        Ok(port) => println!("port {}", port),
        Err(error) => println!("error: {}", error.message),
    }

    match parse_port("70000") {
        Ok(port) => println!("port {}", port),
        Err(error) => println!("error: {}", error.message),
    }

    match parse_port("80x") {
        Ok(port) => println!("port {}", port),
        Err(error) => println!("error: {}", error.message),
    }
}
```

Output:

```text
port 8080
error: port out of range
error: invalid digit found in string
```

`From` is a normal trait:

```rust
pub trait From<T> {
    fn from(value: T) -> Self;
}
```

It lives in `std::core` and is re-exported at the crate root, so no import is
needed. The `?` in `parse_port` sees a `ParseIntError` where an `AppError` is
required, finds the impl and inserts `AppError::from(error)`. The conversion
happens once, at the `?`, not at the return statement.

If you do not want a reusable conversion, `map_err` converts at the call site:

```rust
let port = text
    .parse_i64()
    .map_err(|error| AppError { message: error.message() })?;
```

The `From`-based version is shorter when the same conversion is needed in
several places.

## When the conversion is missing

Without an impl, `?` has no way to build the expected error, and the compiler
says so:

```ls,compile-fail
struct AppError {
    message: String,
}

fn parse_port(text: &str) -> Result<i64, AppError> {
    let port = text.parse_i64()?;
    Ok(port)
}

fn main() {
    match parse_port("8080") {
        Ok(port) => println!("{}", port),
        Err(error) => println!("{}", error.message),
    }
}
```

Error:

```text
error[E0308]: the ? operator cannot convert error types: expected AppError, found ParseIntError
  --> example-06.ls:6:16
   |
 6 |     let port = text.parse_i64()?;
   |                ^^^^^^^^^^^^^^^^^
   = note: the ? operator requires the error types to match, or an impl From<Found> for Expected; implement From or use map_err

lsaca: example-06.ls: could not compile example-06.ls due to previous error(s)
```

The note names both fixes. Add the `From` impl, or use `map_err`. There is no
implicit conversion from a parse error to your error, and no blanket conversion
that would make every error fit every other error.

## ? outside a Result function

`main` returns `()`, not `Result`. A `?` in `main` therefore has nothing to
return an error to:

```ls,compile-fail
fn main() {
    let port = "8080".parse_i64()?;
    println!("{}", port);
}
```

Error:

```text
error[E0277]: the ? operator can only be used in a function that returns Result, but this function returns ()
  --> example-07.ls:2:16
   |
 2 |     let port = "8080".parse_i64()?;
   |                ^^^^^^^^^^^^^^^^^^^
   = note: propagate the value with an explicit match, or change the function to return Result

lsaca: example-07.ls: could not compile example-07.ls due to previous error(s)
```

The fix is to move the fallible work into a helper that returns `Result` and
call it from `main` with a `match`, or to handle the error directly in `main`.
A regular `fn main()` cannot return `Result` in 2.5. If a matching error is
fatal, `std::process::exit(1)` reports failure to the shell; chapter 3 covers
exit codes.

## Panics and assertions

A panic is for a bug or an unrecoverable condition. It prints a message to
standard error, names the source location, and exits with code `101`. There is
no unwinding: stack frames are not cleaned up, and `Drop` hooks do not run.
`unwrap` on `None` panics:

```ls,panic
fn main() {
    let maybe: Option<i64> = None;
    println!("{}", maybe.unwrap());
}
```

Panic:

```text
thread 'main' panicked at example-08.ls:3:20:
called `Option::unwrap()` on a `None` value
```

The first line is always `thread 'main' panicked at file:line:column:`; the
second line is the message. `expect("message")` uses your message instead of
the generic one. `panic!("message")` panics directly.

Assertions are panics with a condition. `assert!(condition)` panics with
`"assertion failed"` when the condition is false. `assert_eq!` and
`assert_ne!` compare two values and report both sides:

```ls,panic
fn main() {
    let left = 2;
    let right = 3;
    assert_eq!(left, right);
}
```

Panic:

```text
thread 'main' panicked at example-09.ls:4:5:
assertion `left == right` failed
  left: 2
  right: 3
```

Use assertions for invariants that should never be false in a correct program,
not for input validation. A parse failure from user input belongs in a
`Result`. The panic path is cheap in the happy case, but the process dies and
nothing is cleaned up.

Rust can unwind and catch a panic with `catch_unwind`; lsaca cannot. There is
no panic hook, no backtrace and no `RUST_BACKTRACE`. The file, line and column
in the message are the debugging information you get.

## How ? differs from Rust

Rust's `?` is implemented by the `Try` trait and `FromResidual`; a user type
can opt in, and `?` works in any function whose return type implements the
trait. lsaca's `?` is a built-in operator with two hard-coded cases:

* it works on `Result` and `Option`, and on nothing else;
* it returns early from the enclosing function, so the function must return the
  same kind (`Result` for a `Result` operand, `Option` for an `Option`);
* it converts a `Result` error only when an explicit
  `impl From<FoundError> for ExpectedError` exists;
* there is no `Try` trait, no `FromResidual`, no `Into`, no blanket
  `impl<T> From<T> for T` and no implicit conversion on return or assignment;
* there is no `Option`-to-`Result` conversion and no `?` in `fn main`;
* there are no try blocks.

The supported conversions are exactly the pairs someone wrote with `From`. The
standard library provides the parsers' error types and `io::Error`, but it does
not provide a web of conversions between them. A program that needs to combine
several error types writes one enum and one `From` impl per source error, then
uses `?` normally:

```rust
enum AppError {
    Parse(ParseIntError),
    Io(io::Error),
}

impl From<ParseIntError> for AppError {
    fn from(value: ParseIntError) -> AppError {
        AppError::Parse(value)
    }
}
```

This is the same shape as Rust without the derive macros and the blanket
conversions.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| `Option<T>` | `Some` / `None` | `Some` / `None` | **Same.** Matching, `if let`, `unwrap_or` and the common combinators behave as expected. |
| `Result<T, E>` | `Ok` / `Err` | `Ok` / `Err` | **Same.** Results are ordinary values that can be matched, stored and returned. |
| The `?` operator on `Result` | `Try` / `FromResidual`, extensible | Built-in, `Result` only | **Different model.** The desugaring is fixed; user types cannot implement `?`. |
| The `?` operator on `Option` | Yes | Yes | **Same.** It returns `None` early from a function that returns `Option`. |
| Error conversion at `?` | `From` plus blanket conversions and `Into` | Explicit `impl From<Found> for Expected` only | **Different model.** No identity blanket, no `From<&str>`, no implicit conversion outside `?`. |
| `fn main()` returning `Result` | Allowed | Not allowed; `main` returns `()` | **Not implemented yet.** Use a helper and a `match`, or `std::process::exit`. |
| Parse errors | `FromStr`, `str::parse::<T>` for many types | `parse_i64` / `parse_f64`; generic `parse` only for those two | **Different model.** The parser is a pair of built-in methods, with a `message()` description and no position. |
| The `Error` trait | `std::error::Error` with `source`, downcasting and backtraces | `message()` only, not in the prelude | **Design tradeoff.** The trait is deliberately small; no chain is printed automatically. |
| Error chains and backtraces | Yes | No | **Not implemented yet.** `source()` exists in the trait but is not printed; there is no backtrace. |
| Panics | Unwinding by default, `catch_unwind` | Abort-like, exit `101`, no unwinding | **Different model.** There is no cleanup during a panic; `Drop` does not run. |
| `assert!` / `assert_eq!` / `assert_ne!` | Yes | Yes | **Same.** The macros report the condition and, for equality, both operands. |
| Try blocks and custom `?` | Yes | No | **Not implemented yet.** Use a helper function instead. |

### Migrating from Rust

* Keep `Option`, `Result` and `?`, but remember that `?` works only on
  `Result` and converts only through an explicit `impl From`.
* Make `main` return `()`; use a helper function plus `match`, or
  `std::process::exit`, when a failure must set the exit code.
* Print `message()` yourself: source chains and backtraces are not
  printed or captured.
* Do not rely on `Drop` during a panic: lsaca panics abort-like with exit
  code 101 and there is no `catch_unwind`.

## Summary

* `Option<T>` represents a missing value; `Result<T, E>` represents success or
  a recoverable error.
* `parse_i64` and `parse_f64` return results whose errors expose `message()`.
* `?` returns early from a function on `Err` or `None`.
* `?` converts a `Result` error with `From`; without an impl, use `map_err`.
* `?` does not work in `fn main`, because `main` returns `()`.
* Panics print `thread 'main' panicked at file:line:column:` and exit with
  code `101`; assertions are panics with a condition.
* There is no `Try` trait, no `Into`, no blanket conversion, no error chain and
  no backtrace.

## Exercises

1. Write `fn safe_divide(a: i64, b: i64) -> Result<i64, String>` that returns
   an error when `b` is zero, and call it from `main` with `match`.
2. Add a second error type to `AppError` (for example a `TooLarge` variant) and
   a `From` impl for it. Which `?` sites start compiling?
3. Change `main` to call a helper that returns `Result` instead of using `?`
   directly, then print the error from `main`.
4. Replace an `assert_eq!` with a `match` that prints both values and continues;
   run the program with and without the failing value.

Next: [9. Generics, traits and lifetimes](09-generics-traits-and-lifetimes.md).
