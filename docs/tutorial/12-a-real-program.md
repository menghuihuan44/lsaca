# 12. A real program

The tutorial has covered the pieces separately. This chapter puts them together
in a program you might actually keep: a word-frequency counter that reads text
from standard input, lowercases words, counts them in a HashMap, and prints the
counts in sorted order.

Along the way it shows how a program receives input, arguments and a process
exit status, and how the lsaca commands compare with cargo.

## Reading standard input

read_line() reads one line, strips the trailing newline and returns
Option<String>. It returns None at end of input. That Option is what makes the
loop below terminate:

```ls,stdin=first|second
fn main() {
    while let Some(line) = read_line() {
        println!("got: {}", line);
    }
    println!("done");
}
```

Output:

```text
got: first
got: second
done
```

There is no Result to unwrap and no mutable String buffer to pass in. A line is
either available as an owned String or the stream is finished. This is different
from Rust's std::io::stdin().read_line(&mut buffer), which returns a Result and
keeps the newline in the buffer.

## Reading command-line arguments

args() returns the program arguments as a Vec<String>, excluding the program
name. The shell example shows how they arrive; the run below passes two
arguments explicitly:

```ls,args=alpha,beta gamma
fn main() {
    let args = std::process::args();
    println!("{} arguments", args.len());
    for arg in args {
        println!("{}", arg);
    }
}
```

Output:

```text
2 arguments
alpha
beta gamma
```

Rust's std::env::args() includes the program name at index 0; lsaca's args()
does not, so the first user argument is always args()[0].

## Counting words

Now combine input, a HashMap and a sorted report. The loop reads until EOF, splits
each line on whitespace, lowercases each word and updates its count. The
get/match/insert sequence stays explicit here; since 2.8.0 the Entry API could
replace it, but it needs a bound entry first and would not shorten this loop:

```ls,stdin=The quick brown fox|The lazy dog|The end
fn main() {
    let mut counts: HashMap<String, i64> = HashMap::new();
    while let Some(line) = read_line() {
        for word in line.split_whitespace() {
            let key = word.to_lowercase();
            let next = match counts.get(&key) {
                Some(count) => *count + 1,
                None => 1,
            };
            counts.insert(key, next);
        }
    }

    let mut keys: Vec<String> = counts.keys().map(|key| key.clone()).collect();
    keys.sort();
    for key in keys {
        println!("{}: {}", key, counts.get(&key).unwrap());
    }
}
```

Output:

```text
brown: 1
dog: 1
end: 1
fox: 1
lazy: 1
quick: 1
the: 3
```

Three details are worth pausing on.

First, counts.get(&key) returns Option<&i64>; the match dereferences the count
before adding one. Second, counts.keys() borrows the map; since 2.7.0 collect
can build a Vec<&String> and would keep the map borrowed for as long as that
vector lives, so this tutorial maps each key to an owned String with clone
before sorting. The report therefore does not borrow the map at all. Third,
keys.sort() sorts String values lexicographically; the map is only read after
the keys are sorted, so iteration order is stable.

If the input is empty, counts stays empty, keys is empty and the program prints
nothing. That is the correct result, not an error.

## Running it from the command line

Assume the program is saved as words.ls. The usual workflow is:

```console
$ printf 'The quick brown fox\nThe lazy dog\n' | lsaca run words.ls
brown: 1
dog: 1
fox: 1
lazy: 1
quick: 1
the: 2
```

The compile-and-run step can be separated. check type-checks without producing a
binary, build produces an executable, and -r builds it with optimizations:

```console
$ lsaca check words.ls
$ lsaca build words.ls
$ ./words
$ lsaca build -r words.ls
```

The output binary is placed in the current directory by default; -o chooses
another directory. An executable is not a package by itself: lsaca packages are
directories with lsaca.toml and src/main.ls, and lsaca run with no file argument
runs the package it finds from the current directory.

## Exit status and errors

A successful program exits with status 0. A program that calls
std::process::exit(code) uses the status it passes. A program that panics exits
with 101. A compile or build failure exits with 1, and a usage error (an unknown
option or missing operand) exits with 2. Scripts can depend on those values.

Compile diagnostics go to standard error and include a code such as E0382 or
E0498. The full catalogue is in
[diagnostic codes](../language/31-error-codes.md), and error handling with
Option, Result and ? is chapter 8.

## How this compares with a cargo project

The source is still one file, but the workflow around it has the same shape:
compile, run, check, build. Cargo calls the directory a package and stores build
output under target/; lsaca stores generated C and cache entries under a cache
directory and copies the final executable to the current directory.

There is no registry, lockfile or workspace in lsaca 2.5. Dependencies are path
dependencies declared in lsaca.toml. `lsaca test` runs executable test programs
under a package's `tests/` directory. `lsaca tree` prints the dependency graph,
`lsaca doc` opens the published tutorial and language reference, and
`lsaca doc --print` prints its URL; there are no
generated API pages. Examples in this tutorial are checked by
scripts/docs_verify.py, and the reference is written as Markdown. The CLI is
intentionally small; the
[roadmap](../language/16-roadmap.md) records the plan, and later releases add
tools only when they pay for themselves.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Reading a line | stdin().read_line(&mut buf) returns Result<usize>; newline stays in buf | read_line() returns Option<String>; newline is stripped | **Different model.** EOF is Option::None, so no separate buffer and no unwrap on every read. |
| Program arguments | env::args() includes the program name | args() excludes the program name | **Design tradeoff.** The common case indexes user arguments directly. |
| Count map updates | Entry API, or get_mut/insert | The Entry API since 2.8.0 (bound to a local), or get/match/insert and get_or_insert | **Different model.** Entry methods take `&mut self`, so bind the entry before calling them; there is no `Occupied`/`Vacant`, `or_default` or moving a value out. |
| Sorting map keys | collect, sort, iterate | map keys to owned Strings, sort, then look up | **Different model.** Since 2.7.0 `collect` can build a `Vec<&T>`, but that keeps the source borrowed; this program clones the keys to end the borrow before sorting. |
| Compile and run | cargo run | lsaca run | **Tooling.** Same idea; lsaca has no subcommand-level manifest resolution beyond the nearest package. |
| Build output | target/debug or target/release | current directory, or -o DIR | **Tooling.** No workspace layout to navigate. |
| Optimization flag | cargo run --release | lsaca run -r | **Tooling.** Same meaning, shorter spelling. |
| Check only | cargo check | lsaca check | **Same.** |
| Tests | `cargo test`; `cargo test --no-run` | `lsaca test`; `lsaca test --no-run` | **Different model.** Tests are ordinary programs under `tests/` with `fn main`; there are no `#[test]` attributes, and tests see only public items. `--filter`, `--exact` and `--skip` select tests; `--no-run` compiles and builds without executing. |
| Dependencies | crates.io, Cargo.lock, workspaces | path dependencies in lsaca.toml; no registry | **Not implemented yet.** Deliberately out of scope for 2.x. |
| Dependency tree | cargo tree | lsaca tree [--depth N] | **Tooling.** Prints name, version and relative directory for every package in the resolved path-dependency graph; --depth N stops below the root. No features or targets to select. |
| Documentation | cargo doc | lsaca doc, or lsaca doc --print | **Tooling.** Opens the published Markdown documentation; docs are the repository's source of truth, not generated from items. |
| Diagnostics | rustc codes; cargo error formatting | lsaca error codes; same E-codes where the rule matches | **Same.** Many codes match Rust (E0382, E0498, E0499, E0502); some differ where the model differs. |

### Migrating from Rust

* Read lines with the prelude helper and parse with `parse_i64`;
  `args()` excludes the program name, unlike `std::env::args()`.
* Entry code works if each entry is bound first:
  `let mut entry = map.entry(k);` then `entry.or_insert(v)`. `and_modify` can
  chain before `or_insert`; `get`/`match`/`insert` and `get_or_insert` are still
  fine. A borrowed collection such as `collect::<Vec<&String>>()` is accepted
  since 2.7.0 but keeps the map borrowed; clone keys before sorting when the
  report should own them.
* Map `cargo run`, `cargo build`, `cargo check` and `cargo test` to
  the `lsaca` commands; output goes to the current directory or `-o`.
* Open the documentation with `lsaca doc`; there is no registry or
  workspace layer to port.

## Summary

* read_line() returns Option<String>; while let reads until EOF.
* args() returns user arguments only, without the program name.
* HashMap get/match/insert is an explicit alternative to Entry; since 2.8.0
  the Entry API is available too when the entry is bound to a local.
* `collect::<Vec<&T>>()` is accepted since 2.7.0 but keeps the source
  borrowed; clone keys before sorting when the result must outlive the borrow.
* The workflow is lsaca check, lsaca build [-r], lsaca run and lsaca test; exit
  codes are 0 success, 1 failure, 2 usage, 101 panic.
* `lsaca test` compiles and runs top-level `tests/*.ls` programs; with
  `--no-run` it compiles and builds them without running. `lsaca doc` opens the
  published documentation, and there is no registry in 2.5. Those are tooling
  gaps, not language gaps.

## Exercises

1. Make the counter ignore words shorter than three characters.
2. Print the ten most frequent words. Which sorting key do you need, and what
   happens on ties?
3. Add an option that reads one file named by args()[0] instead of stdin. Which
   error should the program print if the file does not exist?
4. Change the program to count characters as well as words. Where does
   String::len() differ from a character count?

Next: [Appendix A. The Rust difference matrix](appendix-a-rust-difference-matrix.md).
