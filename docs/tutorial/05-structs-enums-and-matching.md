# 5. Structs, enums and matching

Rust's book introduces structs, enums and `match` together because they are one
idea: a type describes a shape, and a pattern takes the shape apart. lsaca
follows the same design, with a smaller set of decoration features.

## Structs and methods

A struct groups named fields. `impl` adds associated functions (no `self`) and
methods (`&self` or `&mut self`):

```ls
fn abs(n: i64) -> i64 {
    if n < 0 { -n } else { n }
}

struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Point {
        Point { x, y }
    }

    fn manhattan(&self) -> i64 {
        abs(self.x) + abs(self.y)
    }

    fn translate(&mut self, dx: i64, dy: i64) {
        self.x += dx;
        self.y += dy;
    }
}

fn main() {
    let mut point = Point::new(5, -3);
    println!("point = ({}, {})", point.x, point.y);
    println!("manhattan = {}", point.manhattan());
    point.translate(-2, 4);
    println!("moved = ({}, {})", point.x, point.y);
}
```

Output:

```text
point = (5, -3)
manhattan = 8
moved = (3, 1)
```

The field shorthand in `Point { x, y }` is the same as Rust's: when a variable
has the field's name, write only the name. `Point::new` is an associated
function, called with `::`; `manhattan` and `translate` are methods, called with
`.`. Methods that mutate take `&mut self`, and the caller needs a mutable
binding for the same reason a mutable reference needs one.

There are three struct forms:

```ls
struct Meters(i64);

struct Marker;

struct Config {
    name: String,
    retries: i64,
    verbose: bool,
}

fn main() {
    let distance = Meters(12);
    println!("distance = {} m", distance.0);
    let Meters(inner) = distance;
    println!("inner = {}", inner);

    let _marker = Marker;

    let config = Config {
        name: String::from("demo"),
        retries: 3,
        verbose: true,
    };
    let Config { name, retries, .. } = config;
    println!("{} retries={}", name, retries);
}
```

Output:

```text
distance = 12 m
inner = 12
demo retries=3
```

Tuple structs are accessed with `.0`, `.1` and destructured with a tuple-struct
pattern. A unit struct has no fields and is created by naming it, `Marker`. The
`..` in a struct pattern ignores the fields it does not mention; it does not
permit a missing field in a struct literal.

Struct update syntax, `Config { verbose: false, ..base }`, is not implemented.
Build the new value field by field instead; this is listed in the
[limitations page](../language/limitations.md).

## Enums and match

An enum says a value is one of several variants, each with its own payload.
`match` takes the value apart and must cover every variant:

```ls
enum Shape {
    Circle(f64),
    Square(f64),
    Rectangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => 3.14159 * (*radius) * (*radius),
            Shape::Square(side) => (*side) * (*side),
            Shape::Rectangle(width, height) => (*width) * (*height),
        }
    }

    fn name(&self) -> String {
        match self {
            Shape::Circle(_) => String::from("circle"),
            Shape::Square(_) => String::from("square"),
            Shape::Rectangle(_, _) => String::from("rectangle"),
        }
    }
}

fn main() {
    let shapes = vec![
        Shape::Circle(2.0),
        Shape::Square(3.0),
        Shape::Rectangle(2.0, 5.0),
    ];

    for shape in shapes.iter() {
        println!("{} area = {:.2}", shape.name(), shape.area());
    }
}
```

Output:

```text
circle area = 12.57
square area = 9.00
rectangle area = 10.00
```

`shapes.iter()` yields `&Shape`, so `match self` matches a reference. In that
case the bindings `radius`, `side`, `width` and `height` are themselves
references, which is why the example writes `(*radius)` before multiplying.
This is Rust's match ergonomics: you match the reference directly instead of
writing `&Shape::Circle(radius)`. lsaca does not support explicit reference
patterns, so the direct form is the only form.

A missing variant is a compile-time error:

```ls,compile-fail
enum Shape {
    Circle(f64),
    Square(f64),
}

fn main() {
    let shape = Shape::Circle(1.0);
    match shape {
        Shape::Circle(radius) => println!("{}", radius),
    }
}
```

Error:

```text
error[E0004]: non-exhaustive patterns: Square(0) not covered
  --> example-04.ls:8:5
   |
 8 |     match shape {
   |     ^^^^^^^^^^^^^
   = note: match must be exhaustive; add a wildcard arm or cover the missing patterns

lsaca: example-04.ls: could not compile example-04.ls due to previous error(s)
```

Adding `Shape::Square(side) => ...` or `_ => ...` fixes it. The compiler names
the missing pattern, and the `_` arm is the escape hatch when the remaining
cases genuinely share one action.

## Patterns beyond variants

Patterns also match literals, ranges, alternatives and guards. They compose
with tuple structs, named structs and `Option`:

```ls
fn classify(value: i32) -> String {
    match value {
        0 => String::from("zero"),
        1 | 2 => String::from("small"),
        n if n < 0 => String::from("negative"),
        _ => String::from("large"),
    }
}

fn main() {
    for value in vec![-5, 0, 1, 2, 9] {
        println!("{} is {}", value, classify(value));
    }

    let maybe: Option<i64> = Some(7);
    if let Some(number) = maybe {
        println!("number = {}", number);
    }
}
```

Output:

```text
-5 is negative
0 is zero
1 is small
2 is small
9 is large
number = 7
```

The `n if n < 0` arm binds the value and checks a condition; if the guard
fails, matching continues with the next arm. `1 | 2` is an or-pattern. The
final `_` is required because the guards do not prove exhaustiveness to the
compiler.

`if let` is match for one interesting variant. `while let` is the looping form:

```ls
fn main() {
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("{}", top);
    }
}
```

Output:

```text
3
2
1
```

`Option` and `Result` are ordinary enums in the standard library, so all of
this applies to them. Chapter 8 uses `?` to turn nested matches into linear
code.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Named, tuple and unit structs | All three | All three | **Same.** |
| `impl` methods and associated functions | Yes | Yes | **Same.** |
| Field shorthand | `Point { x, y }` | `Point { x, y }` | **Same.** |
| Struct update syntax | `Config { x, ..base }` | Not supported | **Not implemented yet.** Build the value field by field. |
| Derive attributes | `#[derive(Debug, Clone, Copy)]` | No attributes; Copy and Clone are automatic | **Design tradeoff.** Structural derivation covers the common cases, but there is no way to ask for a custom `Debug` format or to opt out of `Copy`. |
| Enums with payloads | Yes | Yes | **Same.** |
| Exhaustive `match` | `E0004` | `E0004` | **Same.** |
| Match guards and or-patterns | Yes | Yes | **Same.** |
| Reference patterns | `&x` patterns and match ergonomics | Match the reference directly; `&` patterns rejected | **Different model.** Bindings from a reference scrutinee are references, so the ergonomic path is the only path. |
| `if let` / `while let` | Yes | Yes | **Same.** |
| `matches!` macro | Yes | No | **Not implemented yet.** Use a `match` that returns `bool`. |
| Associated constants | `const N: usize = 3;` inside `impl` | No associated constants | **Not implemented yet.** Use a free `const` or a function. |
| Trait implementations | `impl Trait for Type` | Only `impl Drop for Type` and protocol traits today | **Different model.** The trait system is smaller; chapter 9 covers what exists. |

The everyday shape of the code is the same. The differences are mostly
decoration: no attributes, no derive list, no struct update. A Rust programmer
will miss `#[derive(Debug)]` first; lsaca's `{:?}` formatting is built in, so the
practical loss is smaller than it looks.

### Migrating from Rust

* Remove derive attributes: `Copy`, `Clone` and `{:?}` formatting are
  structural or built in.
* Replace struct update syntax by constructing the value field by field.
* Match a reference directly instead of using `&` patterns; bindings from
  the reference are already references.
* Replace `matches!` with a small `match` returning `bool`, and
  associated constants with a free `const` or a function.

## Summary

* Structs group named fields; tuple structs and unit structs cover the other
  shapes.
* `impl` holds associated functions and methods; `&mut self` requires a mutable
  binding at the call site.
* Enums carry per-variant payloads; `match` destructures them and must be
  exhaustive.
* Patterns support literals, ranges, or-patterns, guards, structs, tuples and
  tuple structs.
* Matching a reference binds references; dereference with `*` when a value is
  needed.
* `if let` and `while let` are the one-variant forms.

## Exercises

1. Add a `Triangle(f64, f64, f64)` variant to `Shape` and compute its area with
   Heron's formula. The compiler will list every `match` that needs a new arm.
2. Give `Point` a `distance_to(&self, other: &Point) -> f64` method. You will
   need `as f64` and a square root; check the standard library for the function
   name before guessing.
3. Rewrite `classify` to return an enum instead of a `String`. Which version is
   easier to match on later?
4. Write a `while let` loop that drains a `Vec<String>` and prints each word in
   upper case.

Next: [6. Collections and iterators](06-collections-and-iterators.md).
