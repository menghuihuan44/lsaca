# 10. Closures

A closure is a function you write inline, with access to the variables around
it. Closures are the glue of iterator code and callbacks, and their capture rule
is one of the clearest places to see how lsaca's memory model differs from
Rust's.

The complete reference is [Closures](../language/14-closures.md).

## Closures are function values

The syntax is `|params| body`. Parameter and return types are usually inferred
from context, and a closure can be annotated with the fn type it implements:

```ls
fn main() {
    let double: fn(i64) -> i64 = |x| x * 2;
    println!("{}", double(21));

    let add = |a: i64, b: i64| -> i64 { a + b };
    println!("{}", add(2, 3));
}
```

Output:

```text
42
5
```

A closure with no tail expression returns (). Like a named function, a closure
with several statements needs braces.

## Capture is by value

When a closure mentions an outer variable, it captures that variable by value at
the moment the closure is created. Copy values are copied, so the closure keeps
a snapshot:

```ls
fn main() {
    let mut count = 0;
    let read = || count;

    count += 10;
    count += 1;

    println!("{} {}", count, read());
}
```

Output:

```text
11 0
```

The closure captured count when it was 0. Changing the outer binding afterwards
does not change the snapshot inside the closure.

Move-only values are moved into the closure. The closure owns them and the outer
binding becomes unusable:

```ls
fn main() {
    let name = String::from("ana");
    let visit = || println!("visiting {}", name);
    visit();
    visit();
}
```

Output:

```text
visiting ana
visiting ana
```

After the closure is created, name belongs to the closure. The compiler reports
the same use-after-move error as any other move:

```ls,compile-fail
fn main() {
    let name = String::from("ana");
    let visit = || println!("visiting {}", name);
    visit();
    println!("{}", name);
}
```

Error:

```text
error[E0382]: use of moved value: name
  --> example-04.ls:5:20
   |
 5 |     println!("{}", name);
   |                    ^^^^
   = note: example-04.ls:3:44: value moved here
   = note: name has type String, which is not Copy, so the value is moved whenever it is used by value; use .clone() to copy it first

lsaca: example-04.ls: could not compile example-04.ls due to previous error(s)
```

Clone before creating the closure when the outer scope still needs the value.
The same rule applies to a Vec, an Rc handle or a Box.

## Shared borrow capture

Rust closures borrow their environment. lsaca closures still capture by value,
but since 2.7.0 a shared reference — or a value whose type contains only shared
references — may be captured. The closure owns the loan, so the referent stays
alive while the closure is live:

```ls
fn main() {
    let text = String::from("hi");
    let view = &text;
    let show = || println!("{}", *view);
    show();
    show();
}
```

Output:

```text
hi
hi
```

The captured `view` is a Copy reference; the closure environment stores the
two-word view, never the `String`. The borrow checker adopts the loan when the
closure is created: moving or dropping `text` while `show` is live is `E0505`,
and the loan ends at the closure's last use.

A mutable reference is still rejected, because the closure environment may not
hold one:

```ls,compile-fail
fn main() {
    let mut text = String::from("hi");
    let view = &mut text;
    let show = || view.push_str("!");
    show();
    println!("{}", text);
}
```

Error:

```text
error[E0498]: mutable references cannot be captured by closures
  --> example-06.ls:4:19
   |
 4 |     let show = || view.push_str("!");
   |                   ^^^^

lsaca: example-06.ls: could not compile example-06.ls due to previous error(s)
```

The alternative for a mutable capture is to capture an owned value: clone the
String, or capture an Rc handle that the outer scope keeps a copy of.

## The move keyword

lsaca accepts move |x| ... so that Rust code compiles unchanged. Capture is
already by value, so the keyword changes nothing:

```ls
fn main() {
    let label = String::from("moved");
    let show = move || println!("{}", label);
    show();
    show();
}
```

Output:

```text
moved
moved
```

## Mutable captured state

A captured Copy value is a private copy. The closure can update it, and repeated
calls see the update. The outer variable is not changed, because it was copied:

```ls
fn main() {
    let mut count = 0;
    let mut bump = || {
        count += 1;
        count
    };
    println!("{} {}", bump(), bump());
    println!("{}", count);
}
```

Output:

```text
1 2
0
```

If two closures should share one counter, capture two handles to the same Rc
cell instead:

```ls
fn main() {
    let counter = Rc::new(0);

    let first = counter.clone();
    let bump = || first.set(first.get() + 1);

    let second = counter.clone();
    let read = || second.get();

    bump();
    bump();
    bump();
    println!("{} {}", counter.get(), read());
}
```

Output:

```text
3 3
```

This is the lsaca answer to Rust's Rc<RefCell<T>> pattern: Rc is already a
mutable cell, so no extra type and no runtime borrow flag are needed.

## Closures travel like functions

A closure is a fn value. It can be passed to a function, returned from one, and
stored in a struct or a collection. Captured values travel with it.

```ls
fn apply(f: fn(i64) -> i64, x: i64) -> i64 {
    f(x)
}

fn multiplier(factor: i64) -> fn(i64) -> i64 {
    |x| x * factor
}

struct Rule {
    limit: i64,
    accepts: fn(i64) -> bool,
}

fn main() {
    let triple = multiplier(3);
    println!("{}", apply(triple, 7));

    let rule = Rule { limit: 3, accepts: |value| value < 5 };
    println!("{} {}", rule.limit, (rule.accepts)(4));

    let steps: Vec<fn(i64) -> i64> = vec![|x| x + 1, |x| x * 2];
    println!("{} {}", (steps[0])(41), (steps[1])(21));
}
```

Output:

```text
21
3 true
42 42
```

A stored function value is called through its field or index, with parentheses
around the callee: (rule.accepts)(4), (steps[0])(41). An aggregate that holds a
function value is move-only, and .clone() shares the captured environment
instead of deep-copying it.

## Closures in iterator code

Iterator adapters take closures. A capturing closure keeps its snapshot for the
whole pipeline:

```ls
fn main() {
    let offset = 10;
    let values: Vec<i64> = vec![1, 2, 3];

    let mapped: Vec<i64> = values.iter().map(|v| *v + offset).collect();
    println!("{:?}", mapped);

    let filtered: Vec<i64> = mapped.iter().map(|v| *v).filter(|v| *v > 12).collect();
    println!("{:?}", filtered);
}
```

Output:

```text
[11, 12, 13]
[13]
```

The filter closure receives a reference to the element, so it dereferences the
argument with *v. That is ordinary iterator API shape, not a capture rule.

## Why the model differs

Rust gives every closure a unique anonymous type and models capture with the Fn,
FnMut and FnOnce traits. That is flexible, but closure values then need generics
or trait objects to be stored, and their types mention borrows and lifetimes.

lsaca gives every closure the ordinary fn(Args) -> Ret type. Capture is by
value, so the closure owns its environment, the type stays simple, and a closure
can be returned or stored without impl Fn or Box<dyn Fn>. A shared reference can
be captured since 2.7.0, and the closure then owns that loan; a mutable
reference still cannot be captured.

## lsaca and Rust

| Topic | Rust | lsaca | Why |
| --- | --- | --- | --- |
| Closure syntax | \|x\| x + 1 | \|x\| x + 1 | **Same.** |
| Closure type | Unique anonymous type | Ordinary fn(Args) -> Ret | **Different model.** One function-value type keeps storage and returns simple; no impl Fn or Box<dyn Fn>. |
| Capture | By reference by default; move to force ownership | By value always, at creation time | **Different model.** The closure owns its environment, so it cannot dangle; shared references may be captured since 2.7.0, but there is no general by-reference capture. |
| Capture of a reference | Allowed | Shared references and values containing only shared references: allowed since 2.7.0; mutable references: error[E0498]: mutable references cannot be captured by closures | **Partially implemented.** A shared-reference capture is checked like any other stored loan; mutable capture is deferred. |
| move keyword | Forces capture by value | Accepted, but capture is already by value, so it changes nothing | **Design tradeoff.** Accepting it lets Rust code compile unchanged. |
| Fn, FnMut, FnOnce | Three capture traits | No distinction; a closure is just fn(...) | **Design tradeoff.** The by-value rule removes the need for the three traits. |
| Returning a capturing closure | Needs impl Fn(..) or Box<dyn Fn(..)> | Returns fn(i64) -> i64 directly | **Different model.** The environment is owned by the closure value, not borrowed from the stack. |
| Storing closures | Struct generic parameter or trait object | struct field of type fn(..), Vec<fn(..)> | **Different model.** Call through (field)(args); the aggregate is move-only. |
| Shared mutable state | Rc<RefCell<T>> or Arc<Mutex<T>> | Rc<T> is already a mutable cell | **Different model.** No RefCell runtime borrow flag. |
| Iterator adapters | Closures, same shape | Closures, same shape | **Same.** filter receives a reference in both languages. |

### Migrating from Rust

* Expect a closure to be an ordinary `fn(...) -> ...` value that owns its
  captured environment; `move` is accepted but changes nothing.
* Capturing `&T` (or a value containing only shared references) is accepted
  since 2.7.0; share an `Rc<T>` instead of capturing a `&mut T`, which is
  rejected with `E0498`.
* There are no `Fn`, `FnMut` or `FnOnce` bounds and no `impl Fn`:
  store and return `fn(..)` values directly.
* An aggregate that holds a closure is move-only; use `Rc<T>` for shared
  mutable state.

## Summary

* A closure has type fn(Args) -> Ret; annotation is optional.
* Captured variables are captured by value at creation; Copy values are
  snapshotted, move-only values are moved.
* Capture of a shared reference is accepted since 2.7.0 and the closure owns the
  loan; capture of a mutable reference is rejected with E0498; clone or share an
  Rc instead.
* move is accepted and is a no-op.
* Captured state can be mutated inside the closure; use Rc to share it.
* Closures can be passed, returned and stored; an aggregate holding one is
  move-only.

## Exercises

1. Change the snapshot example so the closure captures count after the two
   additions. What output do you expect?
2. Make two closures share one counter without cloning the counter value. Which
   type do you need?
3. Write a function that returns a closure adding a fixed offset, then store
   three such closures in a Vec and call each one.
4. Try to capture `&mut name` in a closure. Read the diagnostic and explain why
   the closure environment rejects a mutable reference.

Next: [11. Smart pointers and shared state](11-smart-pointers-and-shared-state.md).
