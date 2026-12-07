# Deviations from Rust

lsaca borrows Rust's surface syntax and some of its semantics, but it is a
smaller language with an explicitly different memory model. This page catalogs
the deliberate design differences from Rust — decisions, not bugs, that change
how Rust code must be written. Verified gaps and restrictions of the current
release are listed in [Known limitations](limitations.md); the plan is in
[ROADMAP.md](../../ROADMAP.md), the completion matrix in
[STATUS.md](../../STATUS.md), and the user-visible history in
[CHANGELOG.md](../../CHANGELOG.md).

1. **Ownership with automatic `Copy` and `Clone`.** Version 1.4 added ownership
   and move semantics close to Rust's, but the marker traits are derived
   automatically instead of implemented by hand. A type is `Copy` when all of
   its parts are: integers, floats, `bool`, `char`, `()`, tuples, arrays of
   `Copy` elements, `Option<T>` and `Result<T, E>` of `Copy` types, references (including the
   2.0 fat references `&[T]`, `&str` and `&dyn Trait`), and user
   structs/enums whose fields are all `Copy` and which do not implement
   `Drop`. Everything else (`String`, `Vec<T>`, `Rc<T>`, `Box<T>`,
   `Box<dyn Trait>`, `Rc<dyn Trait>`, function values, and user types containing
   them) is move-only. `Clone` is automatic
   too: every type except those that implement `Drop` has `.clone()`, and
   `impl Copy`/`impl Clone` blocks are rejected. `Drop` is the only builtin
   trait with special code generation; user-defined traits exist since 1.5.0 and
   since 2.0 can be used behind a pointer as trait objects, where calls dispatch
   through a vtable. Lifetime parameters are needed for stored references:
   since 2.2.0 a struct, enum or tuple struct may hold a direct `&'a T`/`&'a mut T`
   field; since 2.6.0 a shared reference may also be stored in `Vec`, `Box`, a
   fixed-size array, `Option` or `Result`; since 2.7.0 in tuples and
   user-defined structs and enums, nested in any combination, or captured by a
   closure. All of it is checked by a small conservative pass with no full Rust
   inference (see
   [Lifetimes](29-lifetimes.md)). ORC remains the memory manager — heap allocations are
   reference-counted and freed when the last owner is released, so there is no
   `free`, no `drop(value)` builtin and no `std::mem::drop`. See
   [Ownership and moves](11-ownership-and-moves.md) and
   [Memory model](05-memory-model.md).
2. **References are non-owning and restricted; raw pointers are separate
   unsafe values.** Version 1.3 added `&T` and `&mut T`, with borrow
   expressions (`&place`, `&mut place`), dereference (`*r`) and match
   ergonomics. Since 2.5.0 the raw pointer types `*const T`/`*mut T` also exist
   for C interop and `unsafe` code: a pointer can be made from a reference
   (`&value as *const T`) or an integer cast, compared by address, tested with
   `is_null()` and inspected with `addr()`, but dereferencing, assigning through
   it and `add`/`sub` are unsafe and a pointer is never ORC-managed. Raw pointers
   are not references: they do not borrow, do not keep a value alive and cannot
   be used where a reference is expected. A shared reference may be captured by a
   closure since 2.7.0; a reference still cannot be cast with `as`. Since 2.2.0
   a struct, enum or tuple struct may hold a direct reference field
   (`&'a T`/`&'a mut T`) and then carries a lifetime parameter; since 2.6.0 a
   shared reference may also be stored in `Vec`, `Box`, a fixed-size array,
   `Option` or `Result`, and since 2.7.0 in tuples and user-defined structs and
   enums, nested in any combination. `HashMap` elements, `Rc` payloads,
   mutable-reference elements and mutable-reference closure captures are
   rejected with `E0498`. Version 1.5 adds `==` between
   references, which compares the pointed-to values. Mutable references work for
   scalars, tuples, structs and enums, including user types with heap fields, and
   for the owned heap types `&mut String`, `&mut Vec<T>`, `&mut Rc<T>` and
   `&mut Box<T>`.
   Lifetime syntax is limited to reference fields: a type path may omit its
   lifetime argument, and elision in function signatures follows fixed rules.
   Version 2.0 adds
   unsized borrowed forms — `&[T]`, `&mut [T]`, `&str`, `&mut str` and
   `&dyn Trait`/`&mut dyn Trait` — produced by coercion from `&Vec<T>`,
   `&String`, `&T` or by a slice expression; they are two-word values, and since
   2.2.0 a direct reference field of a struct, enum or tuple struct may hold one
   (tuples and user-defined struct and enum elements are accepted since 2.7.0;
   `Option<&T>` is accepted since 2.6.0). See
   [References and borrowing](12-references-and-borrowing.md) and
   [Slices and str](26-slices-and-str.md).
3. **Modules and packages are compile-time organisation.** Version 1.7 adds
   `mod`/`use`, visibility and multi-file crates, plus a small package manager for
   path dependencies. Modules are erased before code generation: the crate graph
   is resolved and flattened into one program, with no dynamic linking, no
   separate compilation and no runtime lookup. Imports are explicit and non-glob
   (glob imports are rejected), and `use`/`pub use` may alias a module or an item.
   Since 2.4.0 visibility has five forms: private, `pub(crate)`, `pub(super)`,
   `pub(in path)` and `pub`. `pub(super)` is visible in the parent module and its
   descendants; `pub(in path)` names an ancestor module, may start with `crate`,
   `super` or `self`, and rejects a sibling or descendant path with `E0742`.
   Only the root crate has an entry point. Packages use a strict `lsaca.toml`
   subset with path dependencies only: no registry, git dependencies, workspaces,
   features or lockfile. See [Modules](23-modules.md) and
   [Packages](24-packages.md).
4. **Generics are monomorphized and late-checked; dispatch is static unless you
   ask for a trait object.** Version 1.5 adds user-defined generics and traits,
   with deliberate limits: generic items are structs, enums, free functions,
   inherent impls and trait impls; generic code is monomorphized, with no code
   sharing between instantiations. The body of a generic function is checked once
   per concrete instantiation, so a type error appears only for the
   instantiations that are actually used and an unused generic body is never
   checked. Unused type parameters are accepted (Rust rejects them). There are
   no `where` clauses, associated types, const generics, default type parameters
   or specialization. Version 2.0 adds trait objects (`dyn Trait` behind
   `Box`, `Rc`, `&` or `&mut`) for dynamic dispatch and default method
   bodies; traits still cannot declare associated functions, generic methods,
   supertraits, associated types or constants, and only object-safe traits can
   be used as types. See [Generics](17-generics.md),
   [Traits](18-traits.md) and [Trait objects](25-trait-objects.md).
5. **No user macros or general attributes.** The only macros are the builtin
   formatting/assertion macros and `vec!`. There is no `macro_rules!`, no derive
   and no user attribute. Since 2.5.0 `#[repr(C)]` is accepted on a struct (C
   layout) and as a no-op on a union; every other attribute placement or argument
   is `E0771`.
6. **Closures capture by value.** A closure owns its captured environment: it
   copies `Copy` values and moves move-only values into the closure, so the
   original binding becomes unusable unless its value is `Copy`. `move` is
   accepted but changes nothing. Since 2.7.0 a shared reference, or a value whose
   type contains only shared references, may be captured (the closure then holds
   the loan); capturing a mutable reference is still `E0498`. Shared mutable
   state inside a closure is done with a captured `Rc<T>`. Closures and function values are move-only; since 1.5 they can be
   stored in structs, enums, tuples, `Vec`, `Box` and as HashMap values. See
   [Closures](14-closures.md).
7. **Integer defaults, suffixes and pointer-sized types.** The integer types are
   `i8`, `i16`, `i32`, `i64`, `isize`, `u8`, `u16`, `u32`, `u64` and `usize`
   (there are no `i128`/`u128`). An unsuffixed integer literal has type `i32`
   and an unsuffixed float literal has type `f64`; a literal may carry a type
   suffix (`1i64`, `0xFFu8`, `1_000_000usize`, `1.5f32`), and a suffixed literal
   is checked to fit its type. `usize` is the standard type for lengths,
   indices and counts: collection and slice lengths and capacities, indexing,
   `find` offsets, iterator `count` and `enumerate` and `Rc::strong_count` are
   `usize`. An unsuffixed literal in a `usize` context (an index, a `len()`
   comparison, a `usize` parameter) is `usize`, elsewhere it is `i32`. `isize`
   and `usize` are pointer-sized (64 bits on every supported target), cast with
   `as` and print like the other integers.
8. **Characters are scalars; strings are UTF-8.** Since 1.6.0 `char` is a
   `Copy` 32-bit Unicode scalar value with character literals and
   character-literal patterns, and `String` is always valid UTF-8. The string
   API keeps byte-oriented methods (`len`, `find`, `substring`, whose offsets
   are byte indices and whose lengths and indices are `usize`) next to
   character-oriented ones (`char_count`, `chars`, `char_at`, `push`, `pop`,
   `is_char_boundary`). String concatenation borrows its right operand: only
   `String + &str` and `String += &str` are supported, while `String + String`
   and `&str + &str` are rejected. There is no `u8` byte-string type and no
   byte-string literal. See
   [Characters and Unicode](22-characters-and-unicode.md) and
   [Standard library](15-standard-library.md#string).
9. **Arrays are fixed-length values; slices exist only behind references.**
   Version 2.2.0 adds the array type `[T; N]` with the literals `[1, 2, 3]`,
   `[value; N]` and `[]`, `usize` indexing and `.len()`/`.is_empty()`; an array
   is `Copy` when its element type is `Copy`, and `&array` coerces to `&[T]`.
   Since 2.4.0 fixed-size array patterns (`[a, b, c]`, `[]`) match an array of
   exactly that length (`E0308` otherwise), and slice patterns
   (`[a, b, ..]`, `[.., y]`, `[first, .., last]`, `[..]`) match the slice behind
   a `&[T]` or `&mut [T]`; a name `@` pattern binds the whole matched value
   next to its sub-pattern. There is still no iteration over an array by value,
   and an array length must be an integer literal or integer constant
   (`E0435`); the length is limited to 1,048,576 elements. Slices are the
   unsized types `[T]` and `str` from 2.0, which exist only behind `&` or
   `&mut`: `&[T]`,
   `&mut [T]`, `&str` and `&mut str`. A slice expression (`&values[1..3]`)
   produces one, and `&Vec<T>`/`&String`/`&array` coerce to them; `[T]` and
   `str` methods live in the `std` crate. `Vec<T>` remains the growable
   sequence type, and tuples nest. See [Arrays](27-arrays.md) and
   [Slices and str](26-slices-and-str.md).
10. **Restricted patterns.** Since 2.4.0, fixed-size array patterns
    (`[a, b, c]`), slice patterns (`[first, .., last]`) and `@` bindings
    (`whole @ [first, .., last]`) are supported; at most one `..` is allowed in
    a slice pattern. There are still no `ref` patterns, no range patterns and
    no `&` pattern. String-literal and character-literal patterns are supported,
    tuple struct and unit struct patterns were added in 2.1.0, or-patterns
    (`p | q`) and match guards are fully supported, and a reference scrutinee is
    matched with match ergonomics rather than a `&` pattern. See
    [Pattern matching](13-pattern-matching.md).
11. **Loop labels exist, and `loop` can produce a value.** Since 2.2.0 loops
    can be labelled (`'outer: loop`, `'outer: while`, `'outer: for`, and a label
    may precede `while let`) and `break 'outer;`/`continue 'outer;` leave or
    continue the named loop. Since 2.4.0 a `loop` expression has the type of the
    values its `break` statements carry; a bare `break` has value `()`, and all
    breaks must agree (`E0308`). A `break value` inside `while` or `for` is
    `E0571`, a `continue` with a value is `E0308` (the language has no continue
    values), and a label on anything but a loop is `E0001`. See
    [Loop labels](28-loop-labels.md) and
    [Control flow](08-statements-and-control-flow.md#loop).
12. **A standard library crate with iterators and collections.** The 1.5
    release added lazy iterators and the builtin `HashMap<K, V>`; version 2.0
    moved the whole standard library into a normal `std` crate that is embedded
    in the compiler (`stdlib/src/lib.ls`, parsed as `std/*.ls`). In 2.4.0 it
    covers `core` (`Option`, `Result`, `Iterator`), `string`, `char`, `fmt`,
    `math`, `vec`, `iter`, `collections` (`HashSet`, `BTreeSet`,
    `BTreeMap`, `VecDeque`, `BinaryHeap`), `io` (`File`, `Error`/`ErrorKind`,
    the `Read`/`Write`/`Seek`/`BufRead` traits, `BufReader` and `BufWriter`), `fs`, `net`
    (TCP, plus `SocketAddr` and UDP since 2.4.0), `time`, `env`, `process`
    (including `process::Command`) and `error` (the `Error` trait). The 2.5.0
    additions are the C-facing modules `ptr` (raw pointers), `cstring`
    (`CString`), `cstr` (`CStr`) and `mem` (`MaybeUninit<T>`); their unsafe
    operations are documented on each module page and used with the contract in
    [Unsafe code and C FFI](32-unsafe-and-ffi.md).
    Iterators provide `zip`, `chain`, `filter_map`, `take_while`, `skip_while`,
    `step_by`, `rev` and `flat_map` next to `map`, `filter`, `take`, `skip`
    and `enumerate`, with the terminals `collect`, `fold`, `count`, `sum`,
    `product`, `min`, `max`, `any`, `all`, `find`, `position`, `last`, `nth`,
    `reduce`, `inspect` and `for_each`. Since 2.3.0 `.iter()` **borrows** the vector and
    yields `&T`, `.iter_mut()` yields `&mut T`, and `.into_iter()` is the
    consuming form. `HashMap` (keys are the integer types, `bool`, `char` and
    `String`) can be iterated with `for (key, value) in &map`, and its
    `iter()`, `keys()` and `values()` borrow instead of cloning; `HashMap::from`
    builds a map from a vector of pairs, and 2.4.0 adds the entry idioms
    `get_or_insert` and `get_or_insert_with`. Since 2.8.0 a shared reference may
    also be a map value, and `HashMap::entry` returns a borrowed `Entry` value as
    proposed by [RFC 0008](../../rfcs/0008-borrowed-map-values-and-entry.md) (the
    earlier deferral in [RFC 0002](../../rfcs/0002-hashmap-entry.md) is historical).
    The other collection
    types gain constructors and accessors in 2.4.0, listed in the
    [standard library](15-standard-library.md#collections-beyond-hashmap). Formatting still
    has no named or indexed arguments and no integer bases. The `?` operator is
    supported for `Option` and `Result`. The 2.1.0 standard library adds
    `Option::or`, `Option::xor` and `Result::unwrap_err`. Version 2.3
    completes the Rust combinator surface: `Option` gains `or_else`,
    `map_or_else`, `ok_or_else`, `unwrap_or_else`, `is_some_and`,
    `is_none_or` and `and`, and `Result` gains `map_or`, `map_or_else`,
    `or`, `or_else`, `is_ok_and`, `is_err_and`, `inspect`,
    `inspect_err` and `unwrap_or_else`. `Option::unwrap_or_default` still
    waits for the `Default` protocol; [RFC 0003](../../rfcs/0003-derive-and-protocols.md)
    fixes the protocol meanings and keeps them compiler-defined in 2.x, so there
    is no user `Default` impl to wait for yet. Text parameters of
    the standard library take `&str` instead of an owned `String` (`env::var`
    is the one exception: `&str` in, `Result<String, VarError>` out;
    `io::Error::new`/`other` also keep taking an owned `String` message), while
    constructors such as `String::from` keep taking an owned `String`, and a
    string literal in a `&str` position is a static slice that does not
    allocate. The design is fixed; which parts the 2.4.0 compiler implements is
    recorded module by module in the [standard library
    reference](../stdlib/README.md). What exists is documented in
    [Standard library](15-standard-library.md),
    [Standard library reference](../stdlib/README.md),
    [Iterators](19-iterators.md) and [HashMap](20-hashmap.md).
13. **Equality is structural for most values, identity for `Rc`.** Since 1.5,
    `==` works for `Vec`, `Option`, `Result`, tuples, user structs and enums,
    references and `HashMap` as well; structs and enums compare field by field,
    references compare the pointed-to values, and maps compare contents ignoring
    insertion order. `Rc<T>` equality remains identity (same cell), `Box<T>`
    compares structurally, characters compare by scalar value, and function
    values and trait objects have no `==` or `<` (`E0369`).
14. **Controlled unsafety and C FFI, but no threads.** Version 2.5.0 adds
    `unsafe` blocks and `unsafe fn`, raw pointers, `extern "C"` declarations,
    `#[repr(C)]` structs and C-layout unions. The permission is compile-time
    only: generated C is unchanged, and `unsafe` operations are exactly raw
    pointer dereference and assignment, calls to `extern "C"` functions,
    `MaybeUninit::assume_init`, `CStr::from_ptr`, `CString::from_raw`, and union
    construction or field access. The two new keywords are source-breaking:
    `unsafe` and `union` can no longer be identifiers, and `HashSet::union` is
    renamed `union_with`. The safety contract is the programmer's; the
    ORC invariants still hold (never release or forge a count by hand, raw
    pointers never own, and managed values never cross the FFI boundary). Only
    the C ABI is accepted, there are no function pointers, callbacks, variadics
    or `#[link]`, and `std::ptr`/`cstring`/`cstr`/`mem` are the only new modules.
    The generated C is not otherwise exposed to the language. The `extern fn`
    intrinsic from 2.0 remains separate from `extern "C"`: only the `std` crate
    may declare an intrinsic (user code is `E0001`), and it is not a first-class
    value (`E0425`). See [Unsafe code and C FFI](32-unsafe-and-ffi.md) and
    [RFC 0005](../../rfcs/0005-controlled-unsafe-and-ffi.md). The 2.x language and
    v3.0 are still single-threaded by contract; [RFC 0004](../../rfcs/0004-concurrency.md)
    records the 2.x boundary, and [ADR 0002](../../adr/0002-concurrency.md) decides
    that opt-in concurrency (threads, `Arc`, `Send`/`Sync`) is implemented in v3.1.
15. **Partial moves are all-or-nothing.** A `let` pattern that binds an owning
    value (`String`, `Vec`, `Rc`, `Box`, a move-only struct, ...) moves the whole
    initialiser: the bound fields move into the new bindings and the remaining
    fields are dropped, so the source binding is moved from then on (`E0382`).
    Rust keeps the unbound fields usable through the source. A pattern that
    binds only `Copy` values copies them, exactly like Rust. A type with a
    `Drop` impl cannot be destructured by value (`E0509`, same as Rust), and
    `match` moves its scrutinee. See
    [Variables](06-variables-and-mutability.md#destructuring-bindings) and
    [Ownership and moves](11-ownership-and-moves.md).

16. **Lightweight lifetimes, not Rust's.** Since 2.2.0 a struct, enum or tuple
    struct may store direct `&T`/`&mut T` fields. Since the unreleased change after 2.8.0
    the field needs no lifetime annotation and the type needs no lifetime
    parameter (`struct View { data: &[i64] }`); the older annotated form
    (`struct View<'a> { data: &'a [i64] }`) and `impl<'a> View<'a>` blocks are
    still accepted. Since 2.6.0 a shared reference may also be stored in `Vec`,
    `Box`, a fixed-size array, `Option` or `Result`; since 2.7.0 in tuples and
    user-defined structs and enums, nested in any combination, and in a closure
    capture; since 2.8.0 as a `HashMap` value (for example
    `HashMap<String, &'a String>`), with keys still owned. A field written with
    `'_` is `E0106`; a field naming an undeclared lifetime is `E0261`; a
    declared but unused lifetime parameter is `E0392`; and `'static` is **not**
    accepted as a field lifetime:
    `struct View { text: &'static str }` is
    `error[E0498]: the 'static lifetime is not supported yet`. A lifetime used
    only as a type argument counts as used since 2.7.0, so
    `struct Table<'a> { rows: Vec<Row<'a>> }` is accepted. The checker is
    conservative: it has no variance, no outlives relations, does not check that
    named lifetimes are equal, and extends the `E0515`/`E0597` borrow checks to
    aggregates. A returned aggregate may borrow from every reference input; each
    input's loan is tracked. Stored references are tracked at whole-container
    granularity: a move or drop of the referent while the container, collected
    `Vec<&T>`, map or closure is live is `E0505`, and
    `Option::unwrap`/`expect` and `Result` equivalents transfer the loan.
    Whole-map tracking means `clear` releases the map's loans while `remove` and
    a replaced value keep them conservatively. `Rc` payloads,
    mutable-reference elements, mutable-reference closure captures and `'static`
    storage are still rejected (`E0498`), and a map whose value type stores
    references rejects `get_mut`, `get_or_insert`, `get_or_insert_with` and
    `entry` with `E0498`; lifetime relations are deferred beyond 2.8.0. See
    [Lifetimes](29-lifetimes.md).
17. **Error conversion through `From`.** The library provides the `From<T>`
    trait and the `Error` trait's `source` default method. In a function that
    returns a `Result`, `?` converts the found error type into the expected
    error type through a user-written `impl From<Found> for Expected`; without
    one the program is `E0308` with a `From` note. There is no blanket
    `From<T> for T`, no `Into`, no `Try` trait and no `From<&str>` for `String`,
    so conversions are always explicit. See [From and ?](30-from-try.md).
18. **`lsaca fmt` is conservative but package-aware.** The formatter rewrites
    indentation (four spaces, a dedent for leading closing delimiters, one extra
    level for a leading `.` in a method chain), trailing whitespace, blank-line
    runs and line endings (CRLF becomes LF), and guarantees exactly one final
    newline; it never reflows or merges lines and never changes token spacing
    inside a line. `lsaca fmt [PATH] [--check]` accepts a file or a directory. A
    directory target — and no PATH inside a package — discovers the nearest
    `lsaca.toml` and formats every `.ls` file under that package's `src`
    directory, validating all modules before writing anything. `--check` lists
    every unformatted file with a relative, forward-slash path and exits 1
    without writing; on a single file it reports `lsaca: would format <file>`.
    A syntax error leaves the file or package untouched. `--stdout` prints the
    result for one file only and cannot be combined with a directory (usage
    error, exit 2). The transformation is idempotent. See
    [Getting started](01-getting-started.md#formatting-source-files).
19. **Methods are not callable as associated functions.** A method exists only in
    method-call position: `value.method()`. Writing it in UFCS form, as
    `Type::method(&value)` or `Rc::strong_count(&handle)`, fails with `E0599`
    ("method `Type::method` cannot be called as an associated function") and a
    note that suggests `value.method()`. Since 2.3.0 this is a deliberate,
    documented restriction with an explanatory diagnostic, not a confusing type
    error: genuine associated functions — `Rc::new(...)`, `String::from(...)` and
    any user `impl` function without `self` — do work with `Type::function(...)`.
    Universal function-call syntax is not planned; protocol dispatch stays
    compiler-defined in 2.x per
    [RFC 0003](../../rfcs/0003-derive-and-protocols.md).
