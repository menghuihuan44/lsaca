# 11. Smart pointers and shared state

Some data structures need indirection: a list node has to point at the next
node without containing it, and several parts of a program sometimes need to
share one mutable value. lsaca has two owning indirections for this, Box<T> and
Rc<T>, plus trait objects for values whose concrete type is decided at run time.

The reference pages are [Memory model](../language/05-memory-model.md) and
[Trait objects](../language/25-trait-objects.md).

## Box: a value on the heap

Box::new(value) moves a value into a heap allocation and returns the box. A box
has ordinary value semantics: it is move-only, and .clone() makes a deep copy of
the payload. Use .get() to read the payload and .set() to replace it:

```ls
fn main() {
    let boxed = Box::new(10);
    let mut copied = boxed.clone();
    copied.set(20);
    println!("{} {} {}", boxed.get(), copied.get(), boxed == Box::new(10));
}
```

Output:

```text
10 20 true
```

The clone is independent, so changing copied does not affect boxed. Box equality
compares payloads; only Rc identity compares cells.

The main reason to reach for Box is a recursive type. A struct cannot contain
itself directly, because that would need infinite space. A Box is pointer-sized,
so a struct can contain a Box of itself. The classic example is a singly linked
list:

```ls
struct Node {
    value: i64,
    next: Option<Box<Node>>,
}

fn sum(node: Option<Box<Node>>) -> i64 {
    match node {
        Some(boxed) => {
            let value = boxed.get().value;
            value + sum(boxed.get().next.clone())
        }
        None => 0,
    }
}

fn main() {
    let mut head: Option<Box<Node>> = None;
    for value in 1..=4 {
        head = Some(Box::new(Node { value, next: head }));
    }
    println!("{}", sum(head));
}
```

Output:

```text
10
```

The list is built front to back: each new node owns the previous head. sum
consumes the list; boxed.get().next.clone() clones the Option<Box<Node>> tail,
which is a deep copy of the remaining list. The recursive type works because the
indirection is explicit.

## Rc: one cell, many handles

Rc::new(value) creates a shared cell and returns a handle. Cloning the handle
does not clone the payload; it increments the reference count and returns
another handle to the same cell. The cell is mutable through any handle, with
.get() and .set(), even when the handle binding is not mut:

```ls
struct Counter {
    hits: i64,
}

fn main() {
    let cell = Rc::new(Counter { hits: 0 });
    let first = cell.clone();
    let second = cell.clone();
    println!("{}", first.strong_count());

    second.set(Counter { hits: 7 });
    println!("{} {} {}", cell.get().hits, first.get().hits, second.get().hits);

    println!("{}", first == second);
    println!("{}", cell == Rc::new(Counter { hits: 7 }));
}
```

Output:

```text
3
7 7 7
true
false
```

strong_count() reports the number of live handles, including the one it was
called on. All three handles see the same payload, so one set is visible through
all of them. Two Rc handles compare equal only when they point at the same cell;
a fresh Rc with an equal payload is a different cell. Printing an Rc shows the
payload wrapped in Rc(...), as in Rc(Counter { hits: 7 }).

Rc replaces Rust's Rc<RefCell<T>> pattern. lsaca's Rc is already a mutable cell,
so there is no RefCell, no borrow() or borrow_mut(), and no runtime borrow flag.
The tradeoff is that shared mutation is always allowed; the compiler does not
check aliasing inside the cell.

## Cycles and ORC

A cycle is possible when Rc cells point at each other:

```ls
struct Node {
    value: i64,
    next: Option<Rc<Node>>,
}

fn main() {
    let first = Rc::new(Node { value: 1, next: None });
    let second = Rc::new(Node { value: 2, next: Some(first.clone()) });
    first.set(Node { value: 1, next: Some(second.clone()) });
    println!("{} {}", first.strong_count(), second.strong_count());
}
```

Output:

```text
2 2
```

Each cell holds one handle from the local binding and one from the other node,
so both counts are 2. A plain reference-counting system would leak this cycle:
the counts never reach zero because the nodes keep each other alive, and the
local handles cannot reach the cycle after main returns.

lsaca uses ORC, Owned Reference Counting. Acyclic values are still freed
immediately when their count reaches zero; for cycles, a Bacon–Rajan
trial-deletion collector runs automatically over candidate subgraphs. It frees a
cycle once no external handle remains, and runs the Drop hooks of the collected
nodes. There is no collect() function and no way to force a collection, and the
order of drops inside a collected cycle is not specified.

This is why lsaca has no Weak and no Rc::downgrade(): the collector, not a weak
handle, is the answer to cycles. It also has no `Arc`: lsaca is single-threaded
through 2.x and v3.0, and v3.1 adds opt-in concurrency with `Arc`, `Send` and
`Sync` ([ADR 0002](../../adr/0002-concurrency.md)).

## Trait objects: one container, many concrete types

A trait object is a value whose concrete type is chosen at run time. The syntax
is dyn Trait, and an unsized trait object must live behind a pointer:
Box<dyn Trait>, Rc<dyn Trait>, &dyn Trait or &mut dyn Trait.

A Vec<Box<dyn Trait>> can hold different concrete types as long as all of them
implement the trait:

```ls
trait Describe {
    fn describe(&self) -> String;
}

struct Point {
    x: i64,
    y: i64,
}

impl Describe for Point {
    fn describe(&self) -> String {
        return format!("point at ({}, {})", self.x, self.y);
    }
}

struct Circle {
    radius: f64,
}

impl Describe for Circle {
    fn describe(&self) -> String {
        return format!("circle with radius {}", self.radius);
    }
}

fn main() {
    let mut shapes: Vec<Box<dyn Describe>> = Vec::new();
    shapes.push(Box::new(Point { x: 1, y: 2 }));
    shapes.push(Box::new(Circle { radius: 2.5 }));
    for shape in shapes {
        println!("{}", shape.describe());
    }
}
```

Output:

```text
point at (1, 2)
circle with radius 2.5
```

The call shape.describe() is dispatched through the vtable of the concrete
value. Rc<dyn Trait> works the same way with a shared cell:

```ls
trait Describe {
    fn describe(&self) -> String;
}

struct Point {
    x: i64,
    y: i64,
}

impl Describe for Point {
    fn describe(&self) -> String {
        return format!("point at ({}, {})", self.x, self.y);
    }
}

fn main() {
    let shared: Rc<dyn Describe> = Rc::new(Point { x: 3, y: 4 });
    let copy = shared.clone();
    println!("{}", shared.describe());
    println!("{}", copy.strong_count());
}
```

Output:

```text
point at (3, 4)
2
```

Two trait-object rules matter in practice. First, dyn Trait is unsized, so
writing let x: dyn Describe or putting dyn Describe directly in a Vec is an
error; add the pointer. Second, a trait is object safe only when its methods
take &self or &mut self and do not use Self in parameters or return types;
static dispatch through generics is still the default and is cheaper. The
[traits chapter](09-generics-traits-and-lifetimes.md) covers the static side.

## Why the model differs

Rust's Box implements Deref, so *boxed, boxed.field and method calls work
through the pointer. lsaca keeps Box as a plain owned value and exposes get and
set instead. That removes Deref and deref coercion from the language, keeps the
type system smaller, and makes the deep-copy behavior of .clone() explicit.

Rust's Rc is an immutable shared handle; mutation needs RefCell or Cell, with a
runtime borrow flag. lsaca folds sharing and mutation into Rc, which removes a
type and a runtime check but gives up dynamic aliasing checks. Finally, Rust
leaks Rc cycles unless the programmer adds Weak; lsaca pays for a trial-deletion
collector so ordinary Rc graphs are reclaimed.

Object safety, vtable dispatch and the Box<dyn Trait> shapes are the same in both
languages. The differences are in how the pointer is used and how the payload is
reached.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Heap box | Box::new(v) | Box::new(v) | **Same.** |
| Box access | *b, b.field, Deref coercion | b.get(), b.set(v); no deref operator | **Different model.** Box stays an ordinary owned value instead of implementing Deref. |
| Box clone | .clone() when T: Clone | .clone() always deep-copies the payload | **Design tradeoff.** Clone is derived structurally, like Copy, so no Clone bound is written. |
| Recursive types | Box or Rc indirection | Box indirection | **Same.** |
| Shared cell | Rc<T> plus RefCell<T> for mutation | Rc<T> is already mutable through get/set | **Different model.** No RefCell and no runtime borrow flag; shared mutation is unchecked. |
| Handle count | Rc::strong_count(&r) | r.strong_count() | **Same.** |
| Cycles | Leak unless a Weak handle breaks the cycle | ORC trial-deletion collector reclaims unreachable cycles | **Different model.** No Weak type; the runtime does the work. |
| Forcing collection | Not applicable | No collect(); collection is automatic | **Design tradeoff.** Keeps the runtime in control of when candidate subgraphs are scanned. |
| Thread-safe sharing | Arc<T>, Send, Sync | No Arc through v3.0; v3.1 adds opt-in Arc, Send and Sync | **Not implemented yet.** ADR 0002 schedules concurrency for v3.1; Rc stays non-atomic. |
| Trait objects | Box<dyn Trait>, Rc<dyn Trait>, &dyn Trait | Same four pointer forms | **Same.** |
| Accessing a boxed trait object | get/set unavailable through dyn | .get()/.set() rejected with E0001; methods dispatch | **Different model.** The payload is unsized, so only trait methods are reachable. |
| Drop order in a cycle | Unspecified if leaked; drop order otherwise lexical | Unspecified inside a collected cycle | **Same.** |

### Migrating from Rust

* Replace `*b` and Deref-based access with `b.get()` and `b.set(v)`:
  `Box<T>` is an ordinary owned value.
* Replace `Rc<RefCell<T>>` with `Rc<T>` and its `get`/`set` methods;
  there is no runtime borrow flag.
* There is no `Weak` yet, and no `Arc`, `Send` or `Sync` before v3.1; cycles
  are reclaimed by the ORC collector rather than by a weak handle.
* Boxed trait objects dispatch trait methods but reject `get`/`set`, so
  keep payload access behind methods.

## Summary

* Box is a move-only heap value: Box::new, .get(), .set(), deep .clone().
* Box enables recursive types and can own a trait object.
* Rc is a shared mutable cell: .clone() adds a handle, .get()/.set() reach the
  payload, .strong_count() reports handles, == compares identity.
* Rc cycles are reclaimed by the ORC trial-deletion collector; there is no Weak
  and no collect().
* Box<dyn Trait>, Rc<dyn Trait>, &dyn Trait and &mut dyn Trait dispatch through
  a vtable; dyn is always behind a pointer.
* Rust's Deref/RefCell/Weak habits do not transfer; get/set and ORC replace them.

## Exercises

1. Build a list of five nodes and print it from head to tail without consuming
   the list. Which methods do you need for the traversal?
2. Replace Rc with Box in the shared-counter example. What fails, and why?
3. Create two Rc handles to one cell and two Rc handles to two equal-payload
   cells. Predict both == results before running.
4. Add a Drop impl to the cycle Node and observe when the hooks run. Why is the
   order not something the program may depend on?
5. Make a Vec<Box<dyn Describe>> with a third type and call describe on each
   element.

Next: [12. A real program](12-a-real-program.md).
