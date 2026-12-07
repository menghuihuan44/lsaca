# Generics

Version 1.5.0 added user-defined generics. Structs, enums, free functions and
impl blocks can take type parameters, so one definition can be used with
several concrete types. Traits are covered on the [next page](18-traits.md); a trait can carry type
parameters (as `Iterator<T>` does), but a trait method cannot itself be
generic. Generic code is monomorphized: every use of a generic item is
instantiated with concrete types, checked, and compiled separately (see [How
generics are compiled](#how-generics-are-compiled)). Version 2.0 adds runtime
dynamic dispatch through trait objects as well — `Box<dyn Trait>`, `Rc<dyn
Trait>` and `&dyn Trait` — but that is a separate mechanism, covered on
[Trait objects](25-trait-objects.md); generics themselves stay static.

The rules on this page describe lsaca 2.5.0.

## Generic structs

A struct declares its type parameters after its name:

```ls
struct Pair<T> {
    first: T,
    second: T,
}

fn main() {
    let numbers: Pair<i64> = Pair { first: 1, second: 2 };
    let words: Pair<String> = Pair {
        first: String::from("lsaca"),
        second: String::from("1.5"),
    };
    println!("{} {}", numbers.first, numbers.second);
    println!("{} {}", words.first, words.second);
}
```

Output:
```text
1 2
lsaca 1.5
```

Each use of `Pair` names a concrete type: `Pair<i64>` and `Pair<String>` are
different types with the same field layout. A field of a generic struct can
hold any value type, including move-only values such as `String` and `Vec<T>`.
The struct becomes move-only or Copy according to the same rules as any other
struct: `Pair<i64>` is Copy, `Pair<String>` is move-only.

Since 2.1.0 a generic type can also be declared in tuple-struct form:

```rust
struct Pair<T>(T, T);
```

Its fields are `.0` and `.1` and it is constructed as `Pair(1, 2)`; parameter
and field rules are the same as for a named struct (see [Structs, enums and
impl](10-structs-enums-and-impl.md#tuple-and-unit-structs)).

## Generic functions

Type parameters on a function are inferred from the arguments or written with
the turbofish:

```ls
struct Pair<T> {
    first: T,
    second: T,
}

fn pair<T>(first: T, second: T) -> Pair<T> {
    Pair { first, second }
}

fn main() {
    let numbers: Pair<i64> = pair(1i64, 2i64);
    let words: Pair<String> = pair(String::from("a"), String::from("b"));
    println!("{} {}", numbers.first, numbers.second);
    println!("{} {}", words.first, words.second);
}
```

Output:
```text
1 2
a b
```

The return type `Pair<T>` reuses the function's type parameter. Arguments are
moved into the function as usual, so calling `pair` with a `String` moves it.

## Generic enums

Enums take type parameters the same way:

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

A variant payload may refer to the enum's parameters, and matching works on
the instantiated enum exactly like on a non-generic one.

### Recursive generic enums

A generic enum can contain itself through `Box<T>`:

```ls
enum Tree<T> {
    Leaf,
    Node(Box<Tree<T>>, T, Box<Tree<T>>),
}

fn sum(tree: Tree<i64>) -> i64 {
    match tree {
        Tree::Leaf => 0,
        Tree::Node(left, value, right) => sum(left.get()) + value + sum(right.get()),
    }
}

fn main() {
    let tree: Tree<i64> = Tree::Node(
        Box::new(Tree::Leaf),
        2,
        Box::new(Tree::Node(
            Box::new(Tree::Leaf),
            3,
            Box::new(Tree::Leaf),
        )),
    );
    println!("{}", sum(tree));
}
```

Output:
```text
5
```

`Box::get()` returns an owned copy of the boxed value, which is why the
recursive call can consume it; see [Box](15-standard-library.md#box).

## Generic impl blocks

An impl block can be generic too, and `Self` refers to the instantiated type:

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

`Self::new(...)` and `Self { ... }` are both available inside an impl block;
the associated function is called with the turbofish form `Pair::<i64>::new(3,
4)`.

The body of `first` reads a field out of a borrowed `self`, which is only
possible when `T` is Copy. That is fine for the instantiation above, and it is
an example of late checking: the same generic body is rejected for
`Pair<String>` only if that instantiation is actually used (see [How generics
are compiled](#how-generics-are-compiled)).

## Lifetime parameters

A type may also be generic over a lifetime: `struct View<'a> { data: &'a [i64] }`
stores a reference and names the lifetime on the field. Lifetime parameters are
written in the same `<…>` list as type parameters (`struct Pair<'a, T> { first:
&'a T, second: T }`), but they are erased before code generation, so they never
create monomorphic instantiations, never change a type's layout and are not
counted as type arguments for inference. An `impl` block may repeat them, as in
`impl<'a> View<'a> { … }`.

Since the planned 2.9.0 release, a field that stores references does not need a
lifetime annotation: `struct View { data: &[i64] }` is complete, and the
compiler tracks the aggregate loan directly. The older annotated form remains
accepted. If a type does declare a lifetime parameter, at least one field must
use it; otherwise the parameter is `E0392`. A field that names an undeclared lifetime
is `E0261`, a field written with the `'_` lifetime is `E0106`, and a
`'static` field is `E0498`. A type path may still omit an existing lifetime
argument, as in `fn first(view: View) -> i64`; the omitted lifetime is inferred
from the argument. Reference-carrying fields may appear directly, or inside a
supported container or user type such as `Vec<&T>`, `Option<&T>` or
`Row`. See [Lifetimes](29-lifetimes.md) and
[Reference fields and lifetime parameters](10-structs-enums-and-impl.md#reference-fields-and-lifetime-parameters).

## Bounds

A type parameter may require trait bounds with `: Bound`. Trait names and the
builtin `Drop` bound are supported; the callable bounds `Fn(A) -> B` constrain
function and closure values:

```ls
fn apply_twice<F: Fn(i64) -> i64>(f: F, value: i64) -> i64 {
    f(f(value))
}

fn main() {
    let output = apply_twice(|x| x * 2, 3);
    println!("{}", output);
}
```

Output:
```text
12
```

Closure parameter types are inferred from the `Fn(i64) -> i64` bound, so
`|x| x * 2` needs no annotation.

A bound is checked when the generic item is instantiated; a value that does
not satisfy it is rejected with `E0277`. Types that implement a user-defined
trait can be used as bounds too — see [Traits](18-traits.md).

The turbofish names type arguments explicitly, which is useful when they
cannot be inferred from arguments or context:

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
}
```

Output:
```text
1 2
```

A generic item can also have unused type parameters; the definition below is
accepted even though `T` does not appear in a field. (Rust rejects this with
`E0392`; lsaca accepts it, so phantom parameters are allowed.)

```ls
struct Tagged<T> {
    value: i64,
}

fn main() {
    let tagged: Tagged<String> = Tagged { value: 7 };
    println!("{}", tagged.value);
}
```

Output:
```text
7
```

## How generics are compiled

Generics in lsaca are **monomorphized**: each concrete instantiation of a
generic function produces its own checked function and its own C function,
with a deterministic mangled name such as `Pair_i64` or `Tree_String`. There
is no runtime type information for generic instantiations and no dynamic
dispatch *through them*. A `dyn Trait` value is the exception: a call through a
trait object dispatches at runtime through that object's vtable (see [Trait
objects](25-trait-objects.md)), even when the object type itself appears inside
a generic type such as `Vec<Box<dyn Trait>>`.

Instantiation is **late-checked**, in the style of C++ templates:

* The body of a generic function or method is not type-checked when the
  definition is parsed; it is checked once per concrete instantiation, the
  first time that instantiation is used.
* A generic body that is invalid for a particular instantiation reports an
  error at that instantiation. For example `Pair<String>::first()` fails
  because it would move a `String` out of a borrowed value, while
  `Pair<i64>::first()` is fine.
* A generic item that is never instantiated is never checked. An unused
  generic function whose body would be invalid is not reported.
* Because each instantiation is cached, ordinary recursion terminates the
  checker: `fn walk<T>(value: T, n: i64) -> i64` calling `walk(value, n - 1)`
  creates one instantiation, not infinitely many.
* A chain of *different* instantiations that nests more than 128 levels deep
  is rejected with `E0275` (the recursion limit for instantiation).

Methods of an instantiated generic type are looked up like methods of a
concrete type. The examples below show errors reported at the point of
instantiation.

An invalid generic body is only rejected when the instantiation is used:

```ls,compile-fail
struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn first(&self) -> T {
        self.first
    }
}

fn main() {
    let pair: Pair<String> = Pair {
        first: String::from("a"),
        second: String::from("b"),
    };
    println!("{}", pair.first());
}
```

Error:
```text
error[E0507]: cannot move out of a field of type String
  --> example-09.ls:8:9
   |
 8 |         self.first
   |         ^^^^^^^^^^
   = note: use .clone() to copy the value before consuming it

lsaca: example-09.ls: could not compile example-09.ls due to previous error(s)
```

The wrong number of type arguments is reported when the item is named:

```ls,compile-fail
struct Pair<T> {
    first: T,
    second: T,
}

fn main() {
    let pair: Pair<i64, i64> = Pair { first: 1, second: 2 };
    println!("{}", pair.first);
}
```

Error:
```text
error[E0107]: struct Pair takes 1 type argument but 2 were supplied
  --> example-10.ls:7:15
   |
 7 |     let pair: Pair<i64, i64> = Pair { first: 1, second: 2 };
   |               ^^^^

error[E0282]: type annotations needed
  --> example-10.ls:7:32
   |
 7 |     let pair: Pair<i64, i64> = Pair { first: 1, second: 2 };
   |                                ^^^^

lsaca: example-10.ls: could not compile example-10.ls due to previous error(s)
```

A call whose type parameters cannot be inferred is an error:

```ls,compile-fail
fn label<T>() -> i64 {
    7
}

fn main() {
    let value = label();
    println!("{}", value);
}
```

Error:
```text
error[E0283]: type annotations needed for generic arguments
  --> example-11.ls:6:17
   |
 6 |     let value = label();
   |                 ^^^^^^^

lsaca: example-11.ls: could not compile example-11.ls due to previous error(s)
```

And a value that does not satisfy a bound is rejected when the generic
function is instantiated:

```ls,compile-fail
fn apply_twice<F: Fn(i64) -> i64>(f: F, value: i64) -> i64 {
    f(f(value))
}

fn main() {
    let not_callable: i64 = 5;
    println!("{}", apply_twice(not_callable, 1));
}
```

Error:
```text
error[E0277]: the trait bound (i64: fn(i64) -> i64) is not satisfied
  --> example-12.ls:1:19
   |
 1 | fn apply_twice<F: Fn(i64) -> i64>(f: F, value: i64) -> i64 {
   |                   ^^^^^^^^^^^^^^

error[E0618]: call expression requires a function, found i64
  --> example-12.ls:2:5
   |
 2 |     f(f(value))
   |     ^^^^^^^^^^^

error[E0618]: call expression requires a function, found i64
  --> example-12.ls:2:7
   |
 2 |     f(f(value))
   |       ^^^^^^^^

lsaca: example-12.ls: could not compile example-12.ls due to previous error(s)
```

## What generics do not include

* No `where` clauses; bounds are written inline in the parameter list.
* No associated types, no generic type aliases, no generic constants.
* Dynamic dispatch exists since 2.0, but only through trait objects
  (`Box<dyn Trait>`, `Rc<dyn Trait>`, `&dyn Trait` and `&mut dyn Trait`), not
  through generic parameters: a generic use is always monomorphic. A trait
  object can be stored inside a generic type, as in `Vec<Box<dyn Trait>>`.
* No const generics, no default type parameters, no specialization.
* No lifetime bounds, outlives relations or variance: a lifetime parameter only
  names reference fields (2.2.0).
* A generic function's body only has to be valid for the instantiations that
  are actually used; invalid unused instantiations are not diagnosed.
* Generic items are limited to structs, enums, free functions, inherent impls
  and trait impls.

See [Known limitations](limitations.md) for the full list.

## Summary

* Structs, enums, functions, inherent impls and trait impls can be generic with
  `<T>` parameter lists and `: Bound` bounds; since 2.1.0 a generic struct may
  also be a tuple or unit struct, and since 2.2.0 a type may take lifetime
  parameters for reference fields.
* `Self` and `Self::new(...)` / `Self { ... }` work inside generic impls.
* Types are inferred from arguments and context, or named with the turbofish
  form `pair::<i64>(...)`.
* Instantiation is monomorphized and late-checked: each concrete use is
  checked once, never-used instantiations are never checked, and an
  instantiation chain deeper than 128 is `E0275`.
* Unused type parameters are accepted, unlike Rust.
* There are no `where` clauses, associated types, const generics or defaults.
* Dynamic dispatch is available through trait objects since 2.0; generics
  themselves are always monomorphized.

## What next

* Traits and bounds on user types: [Traits](18-traits.md).
* Iterators are built on generic structs: [Iterators](19-iterators.md).
* The standard library: [Standard library](15-standard-library.md).
* Dynamic dispatch with trait objects: [Trait objects](25-trait-objects.md).
* Deviations: [Deviations from Rust](deviations.md); limitations: [Known limitations](limitations.md).
