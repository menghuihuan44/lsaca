# 9. Generics, traits and lifetimes

Generics let one definition work for many types. Traits name shared behavior so
a generic function can say what it needs. Lifetimes let a struct borrow data
without owning it. Rust programmers will recognize all three, but lsaca
implements a deliberately smaller version of each: generic bodies are checked
per instantiation, traits have no associated items, and lifetimes are a light
named-lifetime system for stored references.

The complete references are [Generics](../language/17-generics.md),
[Traits](../language/18-traits.md) and [Lifetimes](../language/29-lifetimes.md).

## Generic functions and structs

A type parameter is a placeholder filled in at the call site. Here `Pair<T>`
holds two values of the same type, and `pair` builds one:

```ls
struct Pair<T> {
    first: T,
    second: T,
}

fn pair<T>(first: T, second: T) -> Pair<T> {
    Pair { first, second }
}

fn main() {
    let numbers = pair::<i64>(1, 2);
    println!("{} {}", numbers.first, numbers.second);

    let words: Pair<String> = pair(String::from("a"), String::from("b"));
    println!("{} {}", words.first, words.second);
}
```

Output:

```text
1 2
a b
```

The type parameter appears in three places: the struct declaration
(`struct Pair<T>`), the function declaration (`fn pair<T>`) and the types
(`Pair<T>`). The call can infer `T` from its arguments, or name it explicitly
with the turbofish, `pair::<i64>(1, 2)`. The explicit form is sometimes
necessary: an unsuffixed integer literal defaults to `i32`, so `pair(1, 2)`
produces a `Pair<i32>` even if the binding is later described as
`Pair<i64>`. There are no implicit numeric coercions, so write the annotation
on the literal, use the turbofish, or let inference do the work.

Generics are a compile-time feature. Each concrete instantiation is checked and
compiled separately; there is no runtime type argument and no dynamic lookup.
Tuple structs and enums accept type parameters too, and a type parameter can be
used recursively through `Box`.

## Generic enums

`Option<T>` and `Result<T, E>` are generic enums, and user-defined enums work
the same way:

```ls
enum Slot<T> {
    Empty,
    Full(T),
}

fn main() {
    let slot: Slot<String> = Slot::Full(String::from("data"));
    match slot {
        Slot::Empty => println!("empty"),
        Slot::Full(value) => println!("{}", value),
    }
}
```

Output:

```text
data
```

The `Empty` variant does not mention `T`; `Full` stores one. `match` binds the
payload by value, just as it does for `Option`. A generic enum can have several
type parameters, and a recursive enum needs a `Box` on the recursive edge so
the size is known.

## Generic impl blocks

Methods live in an `impl` block that repeats the type parameters:

```ls
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Self {
        Self { first, second }
    }

    fn first(&self) -> T {
        self.first
    }
}

fn main() {
    let pair = Pair::<i64>::new(3, 4);
    println!("{}", pair.first());
}
```

Output:

```text
3
```

`Self` names the type being implemented, so `Self { ... }` is the same as
`Pair<T> { ... }` here. Associated functions are called with a type path,
`Pair::<i64>::new(3, 4)`; methods take `self`, `&self` or `&mut self`. A method
that returns `T` by value works when `T` is `Copy` or when the value is moved;
the compiler checks that per instantiation, like the rest of the generic body.

There are no associated types, associated constants or generic methods in 2.5.
A method cannot introduce its own type parameter that is not on the `impl`
block.

## Traits: shared behavior

A trait declares methods that several types can implement. Default method
bodies are allowed; an impl supplies the required methods and may override a
default:

```ls
trait Summary {
    fn title(&self) -> String;

    fn summarize(&self) -> String {
        format!("Summary: {}", self.title())
    }
}

struct Article {
    title: String,
    words: i64,
}

impl Summary for Article {
    fn title(&self) -> String {
        self.title.clone()
    }

    fn summarize(&self) -> String {
        format!("{} ({} words)", self.title, self.words)
    }
}

struct Note {
    title: String,
}

impl Summary for Note {
    fn title(&self) -> String {
        self.title.clone()
    }
}

fn announce<T: Summary>(item: &T) -> String {
    format!("Breaking: {}", item.summarize())
}

fn main() {
    let article = Article {
        title: String::from("lsaca 2.5"),
        words: 900,
    };
    let note = Note {
        title: String::from("todo"),
    };

    println!("{}", announce(&article));
    println!("{}", announce(&note));
}
```

Output:

```text
Breaking: lsaca 2.5 (900 words)
Breaking: Summary: todo
```

`Article` overrides `summarize`; `Note` keeps the default, which calls the
required `title` method. `announce<T: Summary>` accepts any `T` that implements
the trait. The bound is written inline after the parameter name. Several bounds
can be combined with `+`, as in `T: Summary + Display`; there are no `where`
clauses.

Method dispatch prefers an inherent method over a trait method. If two traits
in scope both provide a matching method for the same type, the call is
ambiguous (`E0034`). An `impl Trait for Type` block is only accepted when
`Type` is a struct or enum defined in the program; implementing an external
trait for a built-in type is rejected (`E0118`). A required method that is not
implemented is `E0046`, an unknown method in the impl is `E0407`, and a
signature that does not match is `E0053`.

Rust programmers will miss associated types, supertraits and blanket
implementations. None of them exist here. Trait objects exist, but only behind
`Box`, `Rc`, `&` or `&mut` with `dyn`; generic bounds are the static-dispatch
form covered in this chapter.

## Bounds and monomorphization

The bound on `announce` is checked when the function is instantiated, not when
it is defined. lsaca follows the C++ template model rather than Rust's
up-front generic checking: a generic body is checked once per concrete
instantiation, and an instantiation that is never used is never checked. This
catches mistakes in code you actually use and lets an unused helper sit
unchecked, but it also means an error can appear on a call line instead of in
the generic definition.

When the bound is not satisfied, the call is rejected:

```ls,compile-fail
trait Shape {
    fn area(&self) -> f64;
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

struct NotShape;

fn require_shape<S: Shape>(value: S) {
}

fn main() {
    let square = Square { side: 2.0 };
    require_shape(square);

    let nothing = NotShape;
    require_shape(nothing);
}
```

Error:

```text
error[E0277]: the trait bound (NotShape: Shape) is not satisfied
   --> example-05.ls:25:5
    |
 25 |     require_shape(nothing);
    |     ^^^^^^^^^^^^^^^^^^^^^^

lsaca: example-05.ls: could not compile example-05.ls due to previous error(s)
```

The caret is on the call, because that is where `S` becomes `NotShape`. The
fix is to implement `Shape` for `NotShape`, or to stop passing it. The bound
does not make the call dynamically dispatched: the compiler still produces a
specialized function for each concrete `S`.

Monomorphization has two practical consequences. First, each instantiation is
its own C function with a mangled name, so generic code has no runtime
dictionary and no virtual call. Second, instantiating one generic type inside
another can grow code quickly; the compiler caps the instantiation chain at 128
levels and reports `E0275` beyond that.

## Lifetimes for borrowed fields

A lifetime parameter names how long a borrow lasts. It is needed when a struct
stores a reference, because the struct must not outlive the data it points at:

```ls
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn announce(&self, prefix: &str) -> String {
        format!("{}: {}", prefix, self.part)
    }
}

fn first_line(text: &str) -> Excerpt {
    Excerpt { part: text }
}

fn main() {
    let text = String::from("hello world");
    let excerpt = first_line(text.as_str());
    println!("{}", excerpt.announce("quote"));
}
```

Output:

```text
quote: hello world
```

`Excerpt<'a>` says that `part` borrows a `str` for some duration `'a`. The
`impl` block repeats the parameter. `first_line` takes `&str` and returns an
`Excerpt`; the lifetime is elided because there is exactly one input
reference, so the returned struct is tied to that input. The explicit form is
`fn first_line<'a>(text: &'a str) -> Excerpt<'a>`. The same elision rule applies
to methods: one input reference makes the output reference use its lifetime.

Reading through a reference field auto-dereferences it. A mutable reference
field is written `&'a mut T` and follows the normal single-mutable-borrow rule.
Lifetimes are erased after type checking: they affect which programs compile,
not the generated code.

The path form can omit the lifetime argument when it is inferred, so
`fn first_line(text: &str) -> Excerpt` is accepted. The function still returns
a value tied to `text`; it is not a wildcard lifetime.

## When a lifetime is missing

A reference field must name a lifetime declared on the type. Omitting it is an
error:

```ls,compile-fail
struct Excerpt {
    part: &str,
}

fn main() {
    println!("never compiled");
}
```

Error:

```text
error[E0106]: missing lifetime specifier
  --> example-07.ls:2:11
   |
 2 |     part: &str,
   |           ^
   = note: this reference field needs a named lifetime parameter; declare it on the type and write it on the field, for example struct Item<'a> { field: &'a T }

lsaca: example-07.ls: could not compile example-07.ls due to previous error(s)
```

The note gives the shape of the fix. An undeclared lifetime (`E0261`) and an
unused lifetime parameter (`E0392`) are separate errors. A lifetime parameter
used only as a type argument counts as used, so `struct Table<'a> { row:
Row<'a> }` is accepted; `E0392` means the parameter never appears at all. A
`'static` reference field is rejected with `E0498`, because storing a static
borrow in a struct is not supported in 2.8.0; an explicit `'static` in a
function signature is fine.

## References in containers and aggregates

Since 2.6.0 a shared reference may be stored in an owned container: `Vec<T>`,
`Box<T>`, a fixed-size array `[T; N]`, `Option<T>` and `Result<T, E>`, nested
in any combination, as a struct or enum field, a local, a parameter or a return
value. Since 2.7.0 tuples and user-defined structs, tuple structs and enums can
hold them too, transitively through those containers — a `Vec<Row<'a>>` or a
`Vec<(&'a String, i64)>` — and a closure may capture a value containing only
shared references. Since 2.8.0 a shared reference may also be a `HashMap`
value, as in `HashMap<String, &'a String>` or
`HashMap<String, Vec<&'a String>>`; the keys stay owned. The reference must
still name a declared lifetime, and a `'static` reference field is rejected
with `E0498`. This example prints `hi`:

```ls
struct Holder<'a> {
    value: Option<&'a str>,
}

fn main() {
    let text = String::from("hi");
    let holder = Holder { value: Some(text.as_str()) };
    println!("{}", holder.value.unwrap());
}
```

Output:

```text
hi
```

`Rc` payloads, mutable-reference elements (`Vec<&'a mut T>`) and
mutable-reference closure captures are still rejected with `E0498`. A map whose
value type stores references is shared-only: `get`, `insert`, `remove`,
`clear` and iteration work, while `get_mut`, `entry`, `get_or_insert` and
`get_or_insert_with` are `E0498`. Collecting references into a `Vec` is accepted
since 2.7.0: `.iter().collect::<Vec<&T>>()` adopts the iterator's borrow, and the
target must still be written as a concrete `Vec<T>` type.

Borrowed `HashMap` values and the `Entry` API arrived in 2.8.0. The remaining
borrow-model work — lifetime variance, outlives relations, lifetime equality and
generic lifetime bounds — is still not implemented, and lifetime storage remains
conservative at whole-container granularity. Until those land, store owned values
(`String`, `Vec<T>`, `Box<T>`), store indices or ranges instead of references, or
pass a borrowed slice as a function argument and borrow only for the call.

## What is not implemented yet

The list is short enough to state directly, because the language reference is
the authority on each item:

* no `where` clauses, associated types, associated constants or generic
  methods;
* no supertraits, blanket implementations or specialization;
* no const generics, default type parameters or generic type aliases;
* no lifetime bounds or outlives clauses such as `'a: 'b`, no variance, no
  subtyping between lifetime-parameterized types, and no way to require two
  lifetimes to be equal;
* no references in `Rc` payloads, mutable-reference elements or
  mutable-reference closure captures (shared references are accepted in tuples,
  user-defined types and closure captures since 2.7.0, and as `HashMap`
  values since 2.8.0, though mutable access to a map whose values store
  references is still `E0498`);
* no user-defined `Copy` or `Clone`, and no derive attributes.

The lifetime checker is conservative and single-pass. It rejects many programs
that Rust accepts, but it does not reason about variance or outlives
relationships, so some Rust-accepted programs are rejected and some mistakes
are not caught. When in doubt, tie the returned aggregate to one input
reference and keep the borrow short.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Generic functions, structs and enums | `<T>` everywhere | `<T>` everywhere | **Same.** Type parameters, inference and turbofish have the same shape. |
| Generic impl blocks | `impl<T> Type<T>` | `impl<T> Type<T>` | **Same.** Methods and associated functions are available on the instantiated type. |
| Trait declarations and impls | `trait` / `impl Trait for Type` | `trait` / `impl Trait for Type` | **Same.** Required methods, default bodies and overrides work. |
| Trait bounds | `<T: Trait>`, `where` clauses | `<T: Trait>`, multiple with `+`; no `where` | **Not implemented yet.** The inline form covers the common cases. |
| Generic checking | Bodies checked once, before instantiation | Bodies checked per instantiation | **Different model.** C++-style late checking; unused instantiations are not checked. |
| Trait impl targets | Local trait for foreign type, orphan rules | Only a struct or enum defined in the program | **Design tradeoff.** Built-in and foreign types cannot receive user impls (`E0118`). |
| Associated types, constants, generic methods | Yes | No | **Not implemented yet.** Use a separate trait or a free function. |
| Supertraits and blanket impls | Yes | No | **Not implemented yet.** Repeat the bounds where needed. |
| Const generics and default type parameters | Yes | No | **Not implemented yet.** Use a fixed-size type or a runtime length. |
| Named lifetimes on reference storage | `struct S<'a> { field: &'a T }` | Same, plus shared references in `Vec`, `Box`, arrays, `Option` and `Result` since 2.6.0, in tuples and user-defined types since 2.7.0, and in `HashMap` values since 2.8.0 | **Same for those positions.** A reference field must name a declared lifetime. |
| Lifetime elision | Full elision rules | One input reference flows to the output | **Different model.** A simplified rule; write the lifetime explicitly when there is more than one input. |
| Variance, outlives and lifetime equality | Yes | No | **Not implemented yet.** Still absent through 2.8.0; the checker stays conservative. |
| References in containers and aggregates | `Vec<&T>`, `Option<&T>`, `Box<&T>`, `HashMap` values | Shared references in `Vec`, `Box`, arrays, `Option` and `Result` since 2.6.0, in tuples and user-defined types since 2.7.0, and in `HashMap` values since 2.8.0 | **Different model.** `Rc` payloads, mutable-reference elements, mutable-reference closure captures and mutable access to a map whose values store references are rejected. |
| `'static` reference fields | Yes | Rejected with `E0498` | **Not implemented yet.** Use a named lifetime parameter instead. |
| Trait objects | `dyn Trait` anywhere | Behind `Box`, `Rc`, `&` or `&mut` only | **Different model.** Generic bounds are static dispatch; trait objects are a separate, narrower feature. |
| Generated code | LLVM with monomorphization | One C function per instantiation | **Tooling.** The generated C is readable and names are mangled with crate and module qualifiers. |

### Migrating from Rust

* Put bounds inline instead of in a `where` clause, and replace
  associated types, associated constants and generic methods with separate
  traits or free functions.
* Implement a trait only for a struct or enum defined in the program;
  foreign and built-in types cannot receive user impls.
* Write the lifetime explicitly when more than one input reference could
  flow to the output; elision is deliberately simpler than Rust.
* A shared reference can be stored in `Vec`, `Box`, arrays, `Option`,
  `Result`, tuples and user-defined types (since 2.6.0 for the containers,
  2.7.0 for tuples and user types), as a `HashMap` value since 2.8.0, and
  captured by a closure; `Rc`, mutable-reference elements, mutable-reference
  captures and mutable access to a map whose values store references are still
  rejected. Generic bodies are checked per instantiation, so exercise every
  instantiation you ship.

## Summary

* `struct Pair<T>`, `enum Slot<T>` and `fn pair<T>` introduce type parameters;
  inference or the turbofish supplies the concrete type.
* `impl<T> Pair<T>` holds associated functions and methods for the generic
  type; `Self` names it.
* Traits declare required and default methods; `impl Trait for Type` implements
  them for a local struct or enum.
* A bound `<T: Trait>` is checked at instantiation; the body is checked per
  concrete type, and each instantiation becomes its own function.
* A reference field declares a named lifetime, `&'a T`, and the `impl` block
  repeats it.
* Lifetimes are elided in simple signatures and erased before code generation.
* Shared references in `Vec`, `Box`, arrays, `Option` and `Result` are
  supported since 2.6.0, in tuples and user-defined types since 2.7.0, and as
  `HashMap` values since 2.8.0; variance, outlives and lifetime equality are not
  implemented yet, and `Rc` payloads, mutable-reference elements,
  mutable-reference closure captures and mutable access to a map whose values
  store references remain rejected.

## Exercises

1. Write a generic `Stack<T>` backed by `Vec<T>` with `push` and `pop`. What
   does `pop` return when the stack is empty?
2. Add a `Circle` type and make `Shape` a user-defined trait with an `area`
   method. Write `fn total_area<S: Shape>(shapes: Vec<S>) -> f64` and call it
   with a vector of squares.
3. Change `Excerpt` to store an `i64` index instead of a `&str`, and write a
   method that takes the original text as an argument. Which version is easier
   to use across several strings?
4. Try to put a `&str` in a struct field without declaring a lifetime, read the
   `E0106` diagnostic, then declare `'a` and store `Option<&'a str>`. Rewrite
   the field as an owned `String` and compare. Run `lsaca check` after each
   step.

Next: [10. Closures](10-closures.md).
