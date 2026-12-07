# 4. Understanding ownership

Ownership is the part of lsaca that cannot be inferred from other languages. It
is also the reason lsaca can free memory deterministically without a tracing
garbage collector. This chapter explains the rules with small programs; the
[next chapter](../language/11-ownership-and-moves.md) is the complete reference.

## Every value has one owner

A binding owns its value. When the binding goes out of scope, the value is
released: the compiler calls the `Drop` hook if the type has one, then releases
the fields. Assigning a value to another binding, passing it to a function or
returning it from a function transfers ownership for move-only types:

```ls
fn main() {
    let original = String::from("hello");
    let moved = original;
    println!("moved = {}", moved);
}
```

Output:

```text
moved = hello
```

After `let moved = original;`, `original` is no longer usable. `String` owns a
heap buffer; copying the binding would create two owners of one buffer. Moving
is the cheap and correct answer: the buffer and its ownership transfer, and the
old name stops being valid.

Using the old binding is a compile-time error, not a runtime one:

```ls,compile-fail
fn main() {
    let name = String::from("lsaca");
    let moved = name;
    println!("{}", moved);
    println!("{}", name);
}
```

Error:

```text
error[E0382]: use of moved value: name
  --> example-02.ls:5:20
   |
 5 |     println!("{}", name);
   |                    ^^^^
   = note: example-02.ls:3:17: value moved here
   = note: name has type String, which is not Copy, so the value is moved whenever it is used by value; use .clone() to copy it first

lsaca: example-02.ls: could not compile example-02.ls due to previous error(s)
```

## Copy types

Numbers, booleans, characters, references and aggregates made only of those are
`Copy`. Assignment copies them, and both bindings stay usable:

```ls
struct Point {
    x: i64,
    y: i64,
}

fn main() {
    let point = Point { x: 1, y: 2 };
    let copy = point;
    println!("{} {} {} {}", point.x, copy.x, point.y, copy.y);
}
```

Output:

```text
1 1 2 2
```

Copy is derived from the structure of the type, not declared with a trait
implementation. A struct is Copy when every field is Copy and the struct does
not implement `Drop`; a struct containing a `String` is move-only. Rust reaches
the same answer, but requires `#[derive(Copy, Clone)]` for user types. lsaca has
no derive attributes, so it derives both automatically. That is a small
simplification with one consequence: you cannot opt a field-heavy type out of
Copy.

## Cloning

When an independent copy of a move-only value is what you want, ask for it:

```ls
fn main() {
    let first = String::from("hello");
    let second = first.clone();
    println!("{} and {}", first, second);
}
```

Output:

```text
hello and hello
```

`clone()` allocates a new buffer and copies the contents. It is explicit
because it can be expensive; the compiler will not do it behind your back.
Calling `.clone()` on a `Copy` type compiles and is a no-op copy, which is why
generic code can call it without knowing whether the type owns data.

## Borrowing

Passing a value by reference avoids moving it. A shared reference `&T` allows
reading; a mutable reference `&mut T` allows writing. The owner keeps ownership
in both cases:

```ls
fn length(text: &str) -> usize {
    text.len()
}

fn add_one(value: &mut i64) {
    *value += 1;
}

fn main() {
    let text = String::from("borrowed");
    println!("borrowed has {} bytes", length(text.as_str()));

    let mut number = 41;
    add_one(&mut number);
    println!("number = {}", number);
}
```

Output:

```text
borrowed has 8 bytes
number = 42
```

At any point a value can have any number of shared references, or exactly one
mutable reference, but not both at once. The compiler checks this statically.
The rule is what makes `&mut` safe without runtime locks:

```ls,compile-fail
fn main() {
    let mut text = String::from("hi");
    let view = &text;
    text.push_str("!");
    println!("{}", view);
}
```

Error:

```text
error[E0506]: cannot assign to text because it is borrowed
  --> example-06.ls:4:5
   |
 4 |     text.push_str("!");
   |     ^^^^
   = note: example-06.ls:3:16: shared borrow occurs here

lsaca: example-06.ls: could not compile example-06.ls due to previous error(s)
```

The fix is to end the borrow before mutating, or to take a mutable reference and
do both operations through it. The borrow checker uses a single forward pass
that ends a borrow at its last use (a limited form of non-lexical lifetimes).
Rust's checker is more precise; lsaca's is deliberately conservative and cheap.
The practical difference appears with control flow that returns a borrow from a
branch: lsaca may reject a program that Rust accepts.

References are views, not owners. They cannot outlive the value they point at.
Since 2.6.0 a shared reference can be stored inside `Vec`, `Box`, `Option`,
`Result` or a fixed-size array, since 2.7.0 in tuples and user-defined structs
and enums, nested in any combination, or captured by a closure, and since 2.8.0
as a `HashMap` value. `Rc` payloads, mutable-reference elements and
mutable-reference closure captures still reject one (`E0498`). A reference
field in a struct is allowed when the struct declares a lifetime:

```ls
struct Holder<'a> {
    value: &'a i64,
}

fn main() {
    let number = 7;
    let holder = Holder { value: &number };
    println!("{}", *holder.value);
}
```

Output:

```text
7
```

Lifetime parameters are covered in chapter 9. The important point here is that
the reference is tied to `number`; the compiler rejects a `Holder` that outlives
its referent.

## Shared ownership with Rc

Sometimes one value needs several owners. `Rc<T>` is a reference-counted handle.
Cloning the handle increments the count; dropping it decrements the count, and
the last handle releases the value:

```ls
fn main() {
    let handle = Rc::new(0);
    let copy_one = handle.clone();
    let copy_two = handle.clone();

    println!("handles = {}, value = {}", handle.strong_count(), handle.get());

    copy_one.set(handle.get() + 1);
    copy_two.set(handle.get() + 1);
    println!("value = {}", handle.get());
}
```

Output:

```text
handles = 3, value = 0
value = 2
```

`Rc<T>` in lsaca is a shared mutable cell: `get()` reads and `set()` writes.
Rust's `Rc<T>` is immutable, and mutation goes through `RefCell<T>` or
`Cell<T>`. lsaca has no `RefCell`; the mutability is built into `Rc`. The
tradeoff is fewer types to learn and no runtime borrow flag, at the cost of
losing Rust's dynamic borrow checking. lsaca is single-threaded through 2.x and
v3.0; v3.1 adds opt-in concurrency ([ADR 0002](../../adr/0002-concurrency.md)),
so there is no `Arc` yet.

Cloning an `Rc` is not a deep copy. Only the handle and the reference count
change; the payload is shared.

## Drop and scope

Destructors run deterministically at the end of the owning scope, in reverse
order of declaration. A type can declare its own `Drop` hook:

```ls
struct Loud {
    name: String,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    let loud = Loud { name: String::from("x") };
    println!("body");
}
```

Output:

```text
body
drop x
```

There is no finalizer thread and no tracing collector. The compiler emits the
release calls at the points where scopes end, including early returns and
`break`. A cycle of `Rc` handles cannot be freed by reference counting alone;
lsaca runs a trial-deletion cycle collector at runtime, which is why the memory
model is called ORC. You do not call the collector yourself.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| One owner, moves | Yes | Yes | **Same.** |
| Use after move | `E0382` | `E0382` | **Same.** |
| Copy derivation | `#[derive(Copy, Clone)]` for user types | Structural, automatic; no derive syntax | **Design tradeoff.** Removing attributes keeps the surface small, but a user type cannot opt out of Copy when it is structurally copyable. |
| Explicit clone | `.clone()` | `.clone()` | **Same.** |
| Borrow rules | Many shared xor one mutable | Many shared xor one mutable | **Same.** |
| Borrow checker precision | Full NLL, more programs accepted | Single forward pass, conservative; some accepted-by-Rust programs are rejected | **Different model.** The checker is intentionally cheap and predictable; it proves aliasing, not memory safety, because ORC handles release. |
| References in containers and aggregates | Allowed | Allowed for shared references: `Vec`/`Box`/`Option`/`Result`/arrays since 2.6.0, tuples and user-defined structs and enums since 2.7.0, `HashMap` values since 2.8.0, nested in any combination, and shared closure captures | **Same for these positions.** Still rejected: `Rc` payloads, mutable-reference elements, mutable-reference closure captures, and mutable accessors on a map whose values store references. See [Lifetimes](../language/29-lifetimes.md). |
| Reference fields | `struct S<'a> { r: &'a T }` | Same, and the lifetime annotation is optional in the unreleased change after 2.8.0: `struct S { r: &T }` is the usual spelling; the older annotated form is accepted | **Different model.** Lifetimes are lightweight: checked for the field, then erased. No bounds or variance yet. |
| Closure captures | By reference, by value or `move` | By value; `move` is accepted but a no-op. A shared reference may be captured since 2.7.0 | **Different model.** A mutable-reference capture is rejected; chapter 10 shows the workaround. |
| Shared mutation | `Rc<T>` immutable, `RefCell<T>` for mutation | `Rc<T>` is a mutable cell with `get()`/`set()` | **Different model.** One type instead of two and no runtime borrow flag; `Arc` and opt-in threads arrive in v3.1 (ADR 0002). |
| Cycles | `Rc` cycles leak; `Weak` breaks them | ORC trial-deletion collector reclaims cycles | **Different model.** The runtime pays a small collection cost so user code does not need `Weak`. |
| Drop order | Reverse declaration order, deterministic | Reverse declaration order, deterministic | **Same.** |
| String literal | `&'static str` | `String` by default, static `&str` when expected | **Design tradeoff.** Ownership is chosen from context; see chapter 3. |

The model difference is concentrated in two places: the borrow checker accepts
less than Rust's, and the runtime owns more of the memory story (ORC, cycle
collection, mutable `Rc`). Ordinary ownership code looks the same.

### Migrating from Rust

* Keep moves and borrows, but expect some Rust-accepted borrowing to need
  restructuring: the checker is a single conservative forward pass.
* Borrowed containers and aggregates cover shared references only:
  `Vec<&T>`, `Box<&T>`, `Option<&T>`, `Result<&T, E>` and `[&T; N]` work,
  nested in any combination; tuples and user-defined structs and enums accept
  them since 2.7.0, and since 2.8.0 a `HashMap` value may store one too (keys
  stay owned). `Rc` payloads, mutable-reference elements and mutable-reference
  closure captures are still rejected, mutable access to a map whose values
  store references is rejected with `E0498`, and a reference field needs no
  lifetime annotation (the older annotated form is still accepted).
* Closures capture by value; a shared reference may be captured since 2.7.0, but
  a mutable capture is rejected, so clone a value or share an `Rc<T>` instead.
* Use `Rc<T>` directly for shared mutation: there is no `RefCell` or
  `Weak`, and the ORC collector handles cycles.

## Summary

* A value has one owner; assignment and calls move move-only values.
* `Copy` is structural and automatic; move-only is the default for owning
  types.
* `.clone()` is the explicit deep copy.
* `&T` and `&mut T` borrow without moving; many shared or one mutable.
* `Rc<T>` shares a mutable value and counts handles; the ORC collector reclaims
  cycles.
* `Drop` runs at scope exit, in reverse order, deterministically.

## Exercises

1. Remove the `.clone()` from the cloning example and fix the program by
   borrowing instead. Which function signatures change?
2. Write a function that takes `&mut Vec<i64>` and doubles every element. Then
   write the same function taking `Vec<i64>` by value and returning a new one.
   Which version allocates?
3. Make a struct with a `Drop` impl and a `String` field, create two of them in
   one scope, and predict the drop order before running the program.
4. Try to store a `&i64` in a `HashMap` element. Read the `E0498` message and
   explain which position is still unsupported.

Next: [5. Structs, enums and matching](05-structs-enums-and-matching.md).
