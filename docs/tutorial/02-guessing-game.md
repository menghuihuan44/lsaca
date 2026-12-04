# 2. A guessing game

The Rust book's first real program is a number-guessing game. It is a good first
project because it needs input, parsing, a loop and a comparison, and it fails in
ways a beginner can see immediately. This chapter builds the same game for
lsaca, then explains where the standard library shops differently.

## The rules

The program picks a secret number, asks the player to guess it, and reports
whether each guess is too small or too big. It stops when the guess is correct
and prints how many attempts were used.

There is one deliberate simplification: the secret is fixed at `42`. Rust's
version reaches for the `rand` crate here; lsaca has no package registry yet, so
the tutorial does not pretend otherwise. The exercise at the end shows how to
pass a secret on the command line; a later chapter adds the standard library's
time and environment APIs.

## Reading a line

Input comes from `read_line`, a prelude helper with the signature
`read_line() -> Option<String>`. Run this program with the input `hello`:

```ls,stdin=hello
fn main() {
    println!("Type something:");
    match read_line() {
        Some(line) => println!("you typed: {}", line),
        None => println!("no input"),
    }
}
```

Output:

```text
Type something:
you typed: hello
```

The returned `String` does not include the newline, and `None` means end of
input. Run the next program with the two lines `first` and `second`:

```ls,stdin=first|second
fn main() {
    while let Some(line) = read_line() {
        println!("[{}]", line.trim());
    }
}
```

Output:

```text
[first]
[second]
```

`trim()` removes leading and trailing whitespace, including the `\r` that some
terminals leave behind. It is the right tool for interactive input.

## Parsing the guess

The game needs an integer, not text. `parse_i64` returns a `Result<i64,
ParseIntError>`:

Run this program with the input ` 41 `:

```ls,stdin=41
fn main() {
    match read_line() {
        Some(line) => match line.trim().parse_i64() {
            Ok(number) => println!("parsed {}", number),
            Err(error) => println!("not a number: {}", error.message()),
        },
        None => println!("no input"),
    }
}
```

Output:

```text
parsed 41
```

A failed parse carries an explanation. This program parses a literal so the
failure path can be shown without input:

```ls
fn main() {
    match "forty-two".parse_i64() {
        Ok(number) => println!("parsed {}", number),
        Err(error) => println!("not a number: {}", error.message()),
    }
}
```

Output:

```text
not a number: invalid digit found in string
```

The error type has a `message()` method, so the program can print the parser's
own explanation. `.parse::<i64>()` is the generic spelling and does the same
thing; `parse_i64` is shorter when the type is obvious.

## The complete game

Here is the whole program. It combines `loop`, `match`, `read_line`,
`parse_i64`, integer comparison and `continue`.

```ls,stdin=50|42
fn main() {
    let secret = 42;
    let mut attempts = 0;

    loop {
        print!("Guess a number: ");

        let line = match read_line() {
            Some(line) => line,
            None => break,
        };

        let guess = match line.trim().parse_i64() {
            Ok(value) => value,
            Err(_) => {
                println!("Please enter a number.");
                continue;
            }
        };

        attempts += 1;

        if guess < secret {
            println!("Too small!");
        } else if guess > secret {
            println!("Too big!");
        } else {
            println!("You win in {} attempts!", attempts);
            break;
        }
    }
}
```

Output:

```text
Guess a number: Too big!
Guess a number: You win in 2 attempts!
```

The prompt has no trailing newline, so the player's guess appears on the same
line in a real terminal. When input is piped, the prompt and the first answer
share a line in the captured output, which is exactly what the block above
shows.

The `None` arm is part of the input contract, not decoration. If the program is
run with its input closed (for example, from a script that forgot to feed it
anything), `read_line` returns `None`, `break` ends the loop and the program
exits normally instead of looping forever on an empty string.

## When the input is not a number

The bad-input branch is easy to check by hand:

```console
lsaca run guess.ls
```

Then type:

```text
50
hello
42
```

The transcript is:

```text
Guess a number: Too big!
Guess a number: Please enter a number.
Guess a number: You win in 2 attempts!
```

`continue` skips the rest of the loop body, but it does not skip the
`attempts += 1` line before it. The count only goes up for a guess that parsed.
That ordering is a choice; moving the increment above the parse would count
invalid lines too. Both are defensible, and both are easy to change.

## Building the habit: check, then run

While developing, run the front end without building C:

```console
lsaca check guess.ls
```

This catches type errors, unresolved names and ownership mistakes in about a
tenth of a second for a file this size. `lsaca run` then does the full build and
execution. The same split exists in Rust as `cargo check` and `cargo run`, and
it is worth using even at this scale.

## lsaca and Rust

The control flow is the same; the input and package story is not.

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Loop | `loop { ... break; }` | `loop { ... break; }` | **Same.** |
| Branching | `if` / `else if` / `else` | `if` / `else if` / `else` | **Same.** |
| Match on `Result` | `match input.trim().parse() { Ok(n) => ..., Err(_) => ... }` | `match line.trim().parse_i64() { Ok(n) => ..., Err(_) => ... }` | **Design tradeoff.** lsaca's generic `parse::<T>()` accepts only `i64` and `f64`; the named `parse_i64`/`parse_f64` methods are the direct spelling. The type parameter exists because the standard library is ordinary lsaca code, not because the compiler has a general parsing trait. |
| Reading stdin | `io::stdin().read_line(&mut line)` returning `io::Result<usize>`, newline included | `read_line() -> Option<String>`, newline stripped, `None` at EOF | **Tooling / design tradeoff.** The handle-based `BufRead` API also exists, but the common interactive case is wrapped in a prelude helper that allocates the `String` and turns EOF into `Option`. There is no `io::Result` ceremony at the call site. |
| Random numbers | `rand` crate | No random API in this tutorial; fixed secret | **Not implemented yet.** The package system has no registry, so a third-party crate cannot be fetched. The standard library does expose time and environment APIs if you want a deterministic seed; see [Standard library](../language/15-standard-library.md). |
| Running the program | `cargo run` | `lsaca run` | **Tooling.** One command replaces the Cargo subcommand; there is no manifest discovery beyond the nearest `lsaca.toml`. |
| Adding a dependency | `cargo add rand` edits `Cargo.toml` | Edit `lsaca.toml` and point at a relative path | **Not implemented yet.** There is no registry client, no version solver and no lockfile. |
| Integer type of the guess | Inferred from context, commonly `u32` | `parse_i64` gives `i64`; compare with an `i64` secret | **Design tradeoff.** One signed 64-bit type removes the conversion decisions from the example. The other integer types exist and are used where a size is meaningful. |

The big-picture difference is not in the game logic. It is that Rust's version
is also a lesson in Cargo: you add `rand`, Cargo downloads it, and the lockfile
pins it. lsaca's version is a lesson in a smaller toolchain: the game itself is
the same, but external code arrives as a path dependency you can read.

### Migrating from Rust

* Use the prelude `read_line()` (returns `Option<String>`, newline
  stripped) instead of `io::stdin().read_line(&mut buf)`, and treat
  `None` as end of input.
* Parse with `parse_i64` or `parse_f64`; the guessing-game secret is an
  `i64`, so no `u32` conversion is needed.
* There is no `rand` crate: pass a fixed secret, derive a seed from
  `std::time`, or add local code as a path dependency.

## Summary

* `read_line()` returns `Option<String>` and strips the newline.
* `parse_i64()` returns `Result<i64, ParseIntError>`; `match` handles both
  branches.
* `loop` plus `break` and `continue` is enough for an interactive program.
* `None` from `read_line` is end of input; breaking on it prevents an infinite
  loop in scripts.
* `lsaca check` is the fast feedback loop; `lsaca run` does the full build.

## Exercises

1. Change the secret to a value passed on the command line. `args()` returns a
   `Vec<String>` without the program name; parse `args()[0]` when the vector is
   not empty.
2. Count invalid lines as attempts. Decide whether that makes the score more or
   less fair, and change the message accordingly.
3. Replace the fixed secret with a value derived from `std::time`. Read the
   [standard library reference](../stdlib/time.md) first; the API returns
   seconds or milliseconds, not a random number.
4. Make the program print the range of remaining possibilities after each guess
   (for example `1..=100`). Keep the output stable so it can be tested.

Next: [3. Common programming concepts](03-common-concepts.md).
