# Lifetimes

Version 2.2 adds lightweight lifetimes for storing references in user-defined
aggregate types. Version 2.6 extends the same rule to owned containers: a
shared reference may be stored in a `Vec`, `Box`, fixed-size array, `Option` or
`Result`, including nested combinations of those. Version 2.7 completes the
composition: a shared reference may also sit in a tuple or a user-defined
struct or enum, nested in any combination, a closure may capture one, and a
lifetime parameter used only as a type argument counts as used. A reference
field must still name a declared lifetime parameter. This is not the full
Rust lifetime system: there are no lifetime bounds, outlives requirements,
variance checks or general inference, and all lifetime information is erased
after type checking. The feature exists so a view type can bundle data with a
borrow of that data without copying it.

## Reference fields

A type declares its lifetime parameters in angle brackets, and every reference
field must use a declared lifetime:

```rust
struct View<'a> {
    data: &'a [i64],
}

struct Names<'a> {
    first: &'a str,
    second: &'a str,
}

enum Token<'a> {
    Word(&'a str),
    Number(i64),
}

struct Slice<'a, T> {
    items: &'a [T],
}
```

A reference field that omits its lifetime is rejected with
`error[E0106]: missing lifetime specifier`; there is no implicit lifetime for
fields. A type path may carry lifetime arguments, as in `View<'a>`, and a
lifetime argument that was not declared on the item is reported as
`error[E0261]: undeclared lifetime`.

The values are constructed with ordinary struct syntax, borrowing data that
outlives the aggregate:

```rust
fn main() {
    let values = vec![1i64, 2, 3];
    let view = View { data: &values };
    println!("{}", view.data[1]);
}
```

Reading through a reference field dereferences it automatically. A `&'a mut T`
field gives the aggregate mutable access to the borrowed data, subject to the
same single-mutable-borrow rule as any other `&mut`.

## impl blocks and methods

An `impl` block repeats the lifetime parameters of the type:

```rust
impl<'a> View<'a> {
    fn len(&self) -> usize {
        return self.data.len();
    }

    fn get(&self, index: usize) -> i64 {
        return self.data[index];
    }
}
```

Methods borrow `self`, so the lifetimes of their arguments follow the ordinary
elision rules described below.

## Returning and passing aggregates with references

A function that returns an aggregate containing a reference must tie that
reference to one of its inputs:

```rust
fn make<'a>(values: &'a [i64]) -> View<'a> {
    return View { data: values };
}

fn first<'a>(values: &'a [i64]) -> &'a i64 {
    return &values[0];
}
```

When an aggregate containing a reference is returned, the borrow is attributed
to the receiver or to the single elided input, in the same conservative spirit
as returning a plain reference. Returning an aggregate that borrows a local
value is rejected, just like returning a reference to a local.

## Elision rules

Lifetimes are usually elided. In function and method signatures an elided
`&T` is a fresh input lifetime, and a single input lifetime is used for the
output, exactly as before 2.2; `fn first(values: &[i64]) -> &i64` is
therefore the elided form of the signature above. Type paths may omit
lifetime arguments, so `View` written in a position where the lifetime is
already known means the same as `View<'_>`. There is no inference for
lifetime parameters that appear only in a return type: two elided input
references with one borrowed return still produce
`error[E0106]: missing lifetime specifier`.

`'static` is **not** a supported field lifetime in 2.8.0. Every reference
field must name a lifetime parameter that the type declares; a field such as
`text: &'static str` is rejected with
`error[E0498]: the 'static lifetime is not supported yet` and the note *use a
named lifetime parameter declared by the type*. Write
`struct Name<'a> { text: &'a str }` instead. An explicit `'static` is accepted
in a function signature, but a named parameter is the supported form there as
well.

## Where references may be stored

A shared reference may be stored in these positions:

* fields of user-defined structs, including tuple structs;
* fields of user-defined enums, including variant payloads;
* locals, parameters and return values;
* payloads of `Vec<T>`, `Box<T>`, fixed-size arrays `[T; N]`, `Option<T>` and
  `Result<T, E>`, and in any nesting of those, such as `Vec<Option<&'a T>>` or
  `Box<[&'a T; 4]>`;
* tuple elements, such as `(&'a T, i64)`, and tuple or user-type elements nested
  in the containers above, such as `Vec<(&'a T, i64)>` or `Vec<Row<'a>>`
  (since 2.7.0);
* the captured environment of a closure, when the captured value is a shared
  reference or a value containing only shared references (since 2.7.0);
* `HashMap` values, including nested containers and user types such as
  `HashMap<String, &'a String>`, `HashMap<String, Vec<&'a String>>`,
  `HashMap<String, (&'a String, i64)>` and
  `HashMap<String, HashMap<String, &'a String>>` (since 2.8.0). Map keys stay
  owned; a reference cannot be a key.

These forms accept a shared reference only; a mutable-reference element such as
`Vec<&'a mut T>` or a mutable-reference map value `HashMap<K, &'a mut V>` is
rejected. The remaining rejections use `error[E0498]`. When a reference is
stored in an unsupported position the diagnostic names the supported ones:
`error[E0498]: references cannot be stored in this type (found &i64); v2.8
allows them in Vec, Box, arrays, Option, Result, tuples and user-defined structs
and enums, and HashMap values`. Still rejected are `Rc` payloads,
mutable-reference elements, and closures that capture a mutable reference; a map
whose value type stores references also rejects mutable accessors
(`get_mut`, `entry`, `get_or_insert`, `get_or_insert_with`) with `E0498`.
A reference field with no named lifetime is `E0106`, and a `'static` field
lifetime is `E0498`; see below.

## How much checking is done

The borrow checker tracks an aggregate containing references like any other
value: the borrow lives as long as the aggregate, copying or moving the
aggregate carries the borrow, and dropping or overwriting the aggregate ends
it. A stored reference is tracked at whole-aggregate granularity: the loan
starts when the container, tuple, user aggregate or map is constructed and grows
with `push` or `insert`; it is released on `clear` or at the aggregate's last
use, so the referent can be moved only after that. A `Vec` releases the loan when
the reference is removed with `pop` or `remove`; a `HashMap` keeps the loan
conservatively after `remove` or a replaced value, because the whole map is the
tracked unit. A closure that captures a shared reference takes its own loan,
which ends at the closure's last use.
A view copied out of the container keeps the loan alive, and so does a
temporary `unwrap`/`expect` of a container returned from a function;
`Option::unwrap`/`expect` and the `Result` equivalents transfer the loan, and a
projection through a reference-typed field keeps it. Moving or dropping the
referent while the loan is live is `error[E0505]`. The conservative checks that
reject returning a reference to a local `error[E0515]` and assigning a
temporary borrow `error[E0597]` are extended to aggregates. Beyond that,
checking is intentionally simple: named lifetimes are not compared for
equality or subtyping, there are no outlives bounds, and variance is not
checked, so some programs Rust accepts are rejected and lifetime mistakes are
not all caught at compile time.

## Known limitations in 2.8.0

* References are still rejected in `Rc` payloads, mutable-reference elements
  and closures that capture a mutable reference, and a map whose value type
  stores references rejects mutable accessors with `E0498`. These are the
  remaining storage gaps after 2.8.0.
* There are no lifetime bounds (`'a: 'b`), no outlives requirements, no
  higher-ranked lifetimes, no variance checks and no named-lifetime
  equivalence checks; user types also have no lifetime equality requirement
  for fields that borrow the same data.
* Lifetime inference is limited to the elision rules above. Reference fields
  must name a lifetime parameter; elided reference fields are rejected, and a
  `'static` reference field is rejected with `E0498` ("the 'static lifetime is
  not supported yet").
* Lifetime information is erased after type checking: lifetimes are not part
  of the generated C types and cannot be inspected at run time.
* References into a local value still cannot be returned. Code that would
  need full Rust lifetime analysis must restructure the borrow instead.

## Summary

* A struct, enum or tuple struct field may hold `&'a T` or `&'a mut T`; the
  item must declare `<'a>` and the field must name it.
* Since 2.6.0 a shared reference may also be stored in a `Vec`, `Box`,
  fixed-size array, `Option` or `Result`; since 2.7.0 also in tuples and
  user-defined structs and enums, nested in any combination, as a field,
  element, local, parameter or return value, and captured by a closure; since
  2.8.0 also as a `HashMap` value (keys stay owned). `Rc` and
  mutable-reference elements, mutable-reference closure captures, and mutable
  accessors on a map whose values store references, are rejected with `E0498`.
* `impl<'a> View<'a>` blocks and functions returning such aggregates use the
  same lifetime parameters.
* Elision covers function and method signatures and struct paths; `'static` is
  not accepted as a field lifetime, so name a declared parameter.
* References are storable in `Vec`, `Box`, arrays, `Option`, `Result`, tuples,
  user-defined structs and enums, `HashMap` values, and closure captures, so long
  as they are shared references and every field names a declared lifetime.
* Moving or dropping the borrowed value while an aggregate, map or closure holds
  a live reference is `E0505`; the loan ends at the last use. `clear` on a map
  releases the whole-map loan, while `remove` and a replaced value keep it
  conservatively.
* Checking is conservative and lifetimes are erased before code generation;
  `E0106`, `E0261`, `E0498`, `E0515` and `E0597` are the relevant diagnostics.

## What next

* [References and borrowing](12-references-and-borrowing.md) covers the rules
  for `&` and `&mut` outside aggregates.
* [Structs, enums and impl](10-structs-enums-and-impl.md) covers the types that
  can now hold references.
* [Arrays](27-arrays.md) covers fixed-size values, which can hold shared references since 2.6.0.
* [Trait objects](25-trait-objects.md) covers fat pointers, another form of
  borrowed data.
