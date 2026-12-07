# Program structure

This page describes the structure of a program: crates made of source files and
modules, the kinds of items they contain, and the complete grammar of the
language. Modules and packages have their own chapters —
[Modules](23-modules.md) and [Packages](24-packages.md) — so this page only
summarizes the structure they add.

## Crates and compilation units

A **crate** is one root source file plus every file reachable from it through
external `mod` declarations. The root file is the file named on the command
line, or `src/main.ls` / `src/lib.ls` of a package (see
[Packages](24-packages.md)). A `mod foo;` declaration loads `foo.ls` or
`foo/mod.ls` from the module's directory, recursively; the rules are in
[Modules](23-modules.md#external-modules-and-files).

A **program** is the crate graph of one package: the root crate plus every
package in its `[dependencies]` table, compiled together into one executable. A
single-file program is the smallest case, a root file with no external modules.
Since 2.0 the prelude is the crate root of the `std` crate, which re-exports the
language's builtin types and functions with `pub use`; it is available in every
module without an import (see [Standard library](15-standard-library.md) and the
[standard library reference](../stdlib/README.md)).

Whitespace is insignificant outside literals and comments. The parser processes
each file from beginning to end. An empty file is a syntactically valid crate
root, but a binary crate must contain `fn main` (see below).

## The eleven item kinds

A module — the crate root or any `mod` body — contains a sequence of **items**.
There are exactly eleven kinds:

| Item | Keyword | Purpose |
| --- | --- | --- |
| Function | `fn` | A named function, including `main`. |
| Struct | `struct` | A record with named fields, or — since 2.1.0 — a tuple struct with positional fields or a unit struct with none. |
| Enum | `enum` | A tagged union of unit or tuple variants. |
| Impl | `impl` | Methods and associated functions for a struct or enum type. |
| Constant | `const` | A compile-time constant with a required type annotation. |
| Trait | `trait` | A trait declaration: method signatures with receivers, each optionally with a default body (2.0); implemented for a user struct or enum with `impl Trait for Type`. Added in 1.5.0. |
| Type alias | `type` | A new name for an existing type. |
| Module | `mod` | A nested module: `mod name;` loads a file, `mod name { … }` declares it inline. Added in 1.7.0. |
| Import | `use` | Import names from a module or a dependency crate into the current module. Added in 1.7.0. |
| Union | `union` | A C-layout overlay whose fields all start at offset 0. Added in 2.5.0; see [Unsafe code and C FFI](32-unsafe-and-ffi.md#unions). |
| Extern block | `extern "C"` | Declarations of C functions with no bodies. Added in 2.5.0; see [Unsafe code and C FFI](32-unsafe-and-ffi.md#extern-c-declarations). |

A function item may also be an `extern fn` declaration: it has parameters and a
return type but no body, and only the `std` crate may declare one (user crates
get error `E0001`). Extern declarations are the standard library's interface to
compiler intrinsics. Since 2.5.0 any crate can instead use an `extern "C"`
block to declare real C functions; the two forms are distinct (see
[Functions](09-functions.md#extern-functions)).

Items may also appear **inside a block** — inside a function body, an `if`
branch, a loop body, and so on. Such nested items are scoped to the block that
contains them; see [Nested items and hoisting](#nested-items-and-hoisting).

Anything else at the top level is a syntax error: expressions, `let` statements,
`if`, `match`, `return` and so on only exist inside function bodies. There is no
top-level executable code and no initializer hook.

Visibility is `pub`, `pub(crate)`, `pub(super)`, `pub(in path)` or private (the
default), enforced across modules and crates. Inside one module every item sees
every other item, so visibility only starts to matter when a `mod`, a dependency
crate or a `use` import is involved. See [Modules](23-modules.md#visibility) for
the visibility rules, along with the `use` and `mod` syntax. Attributes are
limited to `#[repr(C)]` on a struct or union declaration (chapter
[32](32-unsafe-and-ffi.md#reprc-structs)).

## Order does not matter

Items are collected before any body is checked, so a function can call another
function defined further down the module, a struct can contain a type defined
later, and an `impl` block can appear before or after the `struct` it belongs to.
The same holds inside inline modules and across module files: the order of `mod`
declarations does not matter. The only ordering rule is the obvious one: a
binary program's entry point must exist in the crate root module.

```ls
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Point {
        Point { x, y }
    }

    fn length_squared(&self) -> i64 {
        self.x * self.x + self.y * self.y
    }
}

trait Doubled {
    fn doubled(&self) -> i64;
}

impl Doubled for Point {
    fn doubled(&self) -> i64 {
        self.x * 2
    }
}

type Meters = i64;

const SCALE: i64 = 2;

enum Shape {
    Circle(f64),
    Square(f64),
}

fn area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.141592653589793 * r * r,
        Shape::Square(side) => side * side,
    }
}

fn main() {
    let p = Point::new(3, 4);
    println!("length squared = {}", p.length_squared());
    println!("scale = {}", SCALE);
    println!("scaled length squared = {}", p.length_squared() * SCALE);
    println!("doubled = {}", p.doubled());
    println!("area(circle 2) = {:.3}", area(Shape::Circle(2.0)));
    let height: Meters = 12;
    println!("height = {} m", height);
}
```

Output:
```text
length squared = 25
scale = 2
scaled length squared = 50
doubled = 6
area(circle 2) = 12.566
height = 12 m
```

The example uses seven of the eleven item kinds, and the `impl` block appears before the
`Point` definition is complete textually — item order does not matter. Note the
restriction on constants: the type of a `const` must be a scalar type or
`String`, and the initializer must be a constant expression. A struct-typed
constant is rejected with `error[E0001]: constants of type Point are not
supported; constant types must be scalars or String`, and a `const` initialized
with a function call is rejected with `E0015` (see [Variables and
mutability](06-variables-and-mutability.md)).

## The entry point: `main`

A binary program must define exactly one `fn main` in the root module of its
root crate. The type checker enforces its shape:

* it must exist (error `E0601` otherwise);
* it must take no parameters (error `E0580`);
* it must not return a value — its return type must be omitted or written as `()`
  (error `E0580`).

The body is an ordinary block; the process exit status is `0` when `main`
returns, `101` if the program panics, and whatever `exit(n)` was given if the
program calls `exit` explicitly.

`main` may not be declared in a nested module or in a dependency crate: a `fn
main` inside a `mod` body is an ordinary function. A package whose root is
`src/lib.ls` is a library package and has no entry point; the CLI refuses to run
it (see [Packages](24-packages.md#package-mode-for-run-build-check-and-emit-c)).
The `require_main` check is what makes a library checkable on its own.

These three programs are rejected:

```ls,compile-fail
fn helper() -> i64 {
    42
}
```

Error:
```text
error[E0601]: main function not found
  --> example-02.ls:1:1
   |
 1 | fn helper() -> i64 {
   | ^
   = note: the program must define fn main()

lsaca: example-02.ls: could not compile example-02.ls due to previous error(s)
```

```ls,compile-fail
fn main(argc: i64) {
    println!("{}", argc);
}
```

Error:
```text
error[E0580]: main function must not take parameters, but it declares 1
  --> example-03.ls:1:4
   |
 1 | fn main(argc: i64) {
   |    ^^^^

lsaca: example-03.ls: could not compile example-03.ls due to previous error(s)
```

```ls,compile-fail
fn main() -> i64 {
    0
}
```

Error:
```text
error[E0580]: main function must return (), but it returns i64
  --> example-04.ls:1:4
   |
 1 | fn main() -> i64 {
   |    ^^^^

lsaca: example-04.ls: could not compile example-04.ls due to previous error(s)
```

Functions other than `main` may of course take parameters and return values;
see [Functions](09-functions.md).

## Nested items and hoisting

An item may be declared inside a block. The declaration creates a name that is
visible in the whole enclosing block, not only after the declaration — items are
hoisted the same way they are at the top level. This is useful for keeping a
helper next to its only caller without polluting the file scope, and for
declaring block-local structs and constants.

```ls
fn main() {
    // The nested function is visible before its declaration.
    println!("twice(21) = {}", twice(21));

    fn twice(x: i64) -> i64 {
        x * 2
    }

    let limit: i64 = 3;
    println!("limit = {}", limit);

    {
        // A nested item is scoped to its block and can shadow an outer name.
        const LIMIT: i64 = 10;
        println!("inner LIMIT = {}", LIMIT);
    }

    println!("outer limit = {}", limit);
    println!("sum(1..=4) = {}", sum_range(1, 4));

    fn sum_range(lo: i64, hi: i64) -> i64 {
        let mut total = 0;
        for i in lo..=hi {
            total += i;
        }
        total
    }
}
```

Output:
```text
twice(21) = 42
limit = 3
inner LIMIT = 10
outer limit = 3
sum(1..=4) = 10
```

Nested items cannot see the local variables of the block that contains them:
a nested function is a normal function, so it only has its parameters and its
own locals. If it needs a value, pass it as a parameter.

## Names

* Two items of any kind cannot share a name in the same module: a `fn` and a
  `struct` called `Point` in one module is error `E0428`. This also applies to
  two functions with the same name and to two constants with the same name.
* An imported name behaves like an item of the module that imported it: an
  import that clashes with another import is error `E0252`, and one that clashes
  with a local item is error `E0255`. See
  [Modules](23-modules.md#import-conflicts).
* Fields within a struct, variants within an enum, and the parameters of one
  function must also be distinct; a repeated struct field is error `E0124`.
* A block may shadow a name from an enclosing scope (for example a nested `const
  LIMIT` above, or a `let` that reuses a variable name). Shadowing is lexical
  and scope-based.
* There is no overloading: a function name identifies exactly one function, and
  method names live in the namespace of their type.

Duplicate top-level definitions are rejected:

```ls,compile-fail
fn main() {
    println!("{}", f());
}

fn f() -> i64 {
    1
}

fn f() -> i64 {
    2
}
```

Error:
```text
error[E0428]: the name 'f' is defined multiple times
  --> example-06.ls:9:4
   |
 9 | fn f() -> i64 {
   |    ^
   = note: example-06.ls:5:4: previous definition of 'f' here

lsaca: example-06.ls: could not compile example-06.ls due to previous error(s)
```

## Statements do not exist at the top level

A top-level file is a sequence of items only. A `let`, a call, or any other
statement outside a function body is a parse error pointing at the offending
token:

```ls,compile-fail
let answer = 42;

fn main() {
    println!("{}", answer);
}
```

Error:
```text
error: expected an item (fn, struct, union, enum, impl, const, type, trait, mod, use, extern or unsafe fn), found let
  --> example-07.ls:1:1
   |
 1 | let answer = 42;
   | ^^^

lsaca: example-07.ls: could not compile example-07.ls due to previous error(s)
```

## `pub` and visibility

Visibility is enforced, and the default is private. `pub` makes an item visible
anywhere in the crate graph, including from dependency crates that can name it;
`pub(crate)` makes it visible only inside its own crate. Inside a single module
visibility changes nothing, because every item in a module sees every other one,
so the following program is the ordinary form written with explicit `pub`
keywords:

```ls
pub struct Counter {
    value: i64,
}

pub const STEP: i64 = 5;

pub fn bump(counter: Counter) -> Counter {
    Counter { value: counter.value + STEP }
}

pub fn main() {
    let c = Counter { value: 0 };
    println!("{}", bump(c).value);
}
```

Output:
```text
5
```

Struct fields are private by default: a field marked `pub` is part of the type's
public interface, and a private field can only be named inside the module that
declares the struct. Enum variants are not annotated with a visibility; once the
enum itself is visible, its variants and their payloads are accessible too:

```ls
pub struct Point {
    pub x: i64,
    pub y: i64,
}

pub enum Shape {
    Empty,
    pub Circle(f64),
}

fn main() {
    let point = Point { x: 1, y: 2 };
    println!("{} {}", point.x, point.y);
    match Shape::Circle(2.0) {
        Shape::Empty => println!("empty"),
        Shape::Circle(radius) => println!("circle {}", radius),
    }
}
```

Output:
```text
1 2
circle 2
```

The parser also accepts a `pub` prefix before an `impl` block and on a trait
method, but neither carries a visibility: impl blocks are not nameable, and trait
methods are always public. `pub(super)` and `pub(in path)` are full visibility
forms since 2.4.0 (the named path must be an ancestor module); see
[Modules](23-modules.md#visibility) for the visibility matrix and
[Packages](24-packages.md#using-a-dependency) for visibility across crate
boundaries.

## The complete grammar

The grammar below is the authoritative EBNF of the current parser.
Optional parts are written with `[...]`, repetitions with `*` and `+`, and
alternatives with `|`. It is reproduced here for reference; the individual
pages explain each construct in detail.

```ebnf
program      = item* EOF ;
item         = fnItem | externFnItem | externBlockItem | structItem | unionItem
             | enumItem | implItem | traitItem | constItem | typeItem | modItem
             | useItem ;
vis          = [ "pub" | "pub" "(" "crate" ")" | "pub" "(" "super" ")"
             | "pub" "(" "self" ")" | "pub" "(" "in" path ")" ] ;
attribute    = "#" "[" "repr" "(" "C" ")" "]" ;
fnItem       = vis [ "unsafe" ] "fn" IDENT genericParams? "(" params? ")" ( "->" type )? block ;
externFnItem = vis "extern" "fn" IDENT "(" params? ")" ( "->" type )? ";" ;
externBlockItem = vis "extern" STRING "{" externDecl* "}" ;
externDecl   = vis "fn" IDENT "(" params? ")" ( "->" type )? ";" ;
genericParams= "<" genericParam ( "," genericParam )* ","? ">" ;
genericParam = lifetimeParam | IDENT ( ":" bound ( "+" bound )* )? ;
lifetimeParam= LIFETIME ;
bound        = callableBound | pathType ;
callableBound= "Fn" "(" typeArgs? ")" ( "->" type )? ;
params       = param ( "," param )* ","? ;
param        = "self" | "&" "self" | "&" "mut" "self" | "mut"? IDENT ":" type ;
structItem   = vis attribute? "struct" IDENT genericParams? ( "{" fieldDefs? "}" | tupleTypes? ";" ) ;
unionItem    = vis attribute? "union" IDENT "{" fieldDefs? "}" ;
fieldDefs    = fieldDef ( "," fieldDef )* ","? ;
fieldDef     = [ "pub" ] IDENT ":" type ;
tupleTypes   = type ( "," type )* ","? ;
enumItem     = vis "enum" IDENT genericParams? "{" variants? "}" ;
variants     = variant ( "," variant )* ","? ;
variant      = [ "pub" ] IDENT ( "(" typeArgs? ")" )? ;
implItem     = vis "impl" genericParams? type ( "for" type )? "{" fnItem* "}" ;
traitItem    = vis "trait" IDENT genericParams? "{" traitFnItem* "}" ;
traitFnItem  = [ "pub" ] "fn" IDENT "(" params? ")" ( "->" type )? ( ";" | block ) ;
constItem    = vis "const" IDENT ":" type "=" expr ";" ;
typeItem     = vis "type" IDENT "=" type ";" ;
modItem      = vis "mod" IDENT ( ";" | "{" item* "}" ) ;
useItem      = vis "use" useTree ";" ;
useTree      = "*" | "{" useTree ( "," useTree )* ","? "}"
             | useSegment ( "as" IDENT | "::" useTree )? ;
useSegment   = IDENT | "crate" | "self" | "super" ;

block        = "{" stmt* tail? "}" ;
stmt         = letStmt | item | exprStmt | blockLikeStmt | ";" ;
letStmt      = "let" pattern ( ":" type )? "=" expr ";" ;
exprStmt     = expr ";" ;
blockLikeStmt= block | ifExpr | matchExpr | loopExpr | whileExpr | forExpr ;
tail         = expr ;

expr         = assignExpr ;
assignExpr   = orExpr ( assignOp assignExpr )? ;
assignOp     = "=" | "+=" | "-=" | "*=" | "/=" | "%=" | "&=" | "|=" | "^=" | "<<=" | ">>=" ;
orExpr       = andExpr ( "||" andExpr )* ;
andExpr      = cmpExpr ( "&&" cmpExpr )* ;
cmpExpr      = bitorExpr ( ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) bitorExpr )* ;
bitorExpr    = bitxorExpr ( "|" bitxorExpr )* ;
bitxorExpr   = bitandExpr ( "^" bitandExpr )* ;
bitandExpr   = shiftExpr ( "&" shiftExpr )* ;
shiftExpr    = addExpr ( ( "<<" | ">>" ) addExpr )* ;
addExpr      = mulExpr ( ( "+" | "-" ) mulExpr )* ;
mulExpr      = castExpr ( ( "*" | "/" | "%" ) castExpr )* ;
castExpr     = unaryExpr ( "as" type )* ;
unaryExpr    = ( "-" | "!" | "*" | "&" [ "mut" ] ) unaryExpr | postfixExpr ;
postfixExpr  = primary ( call | methodCall | "." IDENT | "." INT | "[" indexOrSlice "]" | "?" )* ;
indexOrSlice = expr | sliceRange ;
sliceRange   = expr? ( ".." | "..=" ) expr? ;
call         = "(" args? ")" ;
methodCall   = "." IDENT ( "::" "<" typeArgs ">" )? "(" args? ")" ;
args         = expr ( "," expr )* ","? ;
primary      = INT | FLOAT | CHAR | STRING | "true" | "false"
             | "(" ")" | "(" expr ")" | tupleExpr
             | path | structLiteral | vecExpr | macroCall
             | ifExpr | matchExpr | loopExpr | whileExpr | forExpr | block
             | "unsafe" block | closure | "break" label? expr?
             | "continue" label? | "return" expr? | arrayExpr ;
path         = pathIdent ( ( "::" pathIdent ) | ( "::" "<" typeArgs ">" ) )* ;
pathIdent    = IDENT | "self" | "Self" ;
tupleExpr    = "(" expr "," ")" | "(" expr ( "," expr )+ ","? ")" ;
structLiteral= path "{" ( fieldInit ( "," fieldInit )* ","? )? "}" ;
fieldInit    = IDENT ":" expr | IDENT ;
arrayExpr    = "[" ( expr ( "," expr )* ","? | expr ";" expr )? "]" ;
vecExpr      = "vec" "!" ( "[" vecItems? "]" | "(" vecItems? ")" ) ;
vecItems     = expr ( "," expr )* ","? | expr ";" expr ;
macroCall    = IDENT "!" "(" args? ")" ;
ifExpr       = "if" ( "let" pattern "=" expr | expr ) block ( "else" ( ifExpr | block ) )? ;
matchExpr    = "match" expr "{" matchArm* "}" ;
matchArm     = pattern ( "if" expr )? "=>" expr ","? ;
loopExpr     = label? "loop" block ;
whileExpr    = label? "while" ( "let" pattern "=" expr | expr ) block ;
forExpr      = label? "for" pattern "in" ( expr ( ".." | "..=" ) expr | expr ) block ;
label        = LIFETIME ;
closure      = "move"? ( "||" | "|" closureParams? "|" ) ( "->" type )? expr ;
closureParams= closureParam ( "," closureParam )* ","? ;
closureParam = primaryPattern ( ":" type )? ;

pattern      = orPattern ;
orPattern    = primaryPattern ( "|" primaryPattern )* ;
primaryPattern = "_" | "mut"? IDENT [ "@" primaryPattern ]
             | "true" | "false" | CHAR | INT | FLOAT | STRING | "-" ( INT | FLOAT )
             | "(" ")" | "(" pattern ")" | tuplePattern
             | path ( "(" patternList? ")" )?
             | path "{" ( fieldPat ( "," fieldPat )* ( "," ".." )? ","? | ".." )? "}"
             | arrayPattern ;
arrayPattern = "[" ( pattern ( "," pattern )* ( "," ".." ( "," pattern )* )? ","? | ".." ( "," pattern )* ","? )? "]" ;
patternList  = pattern ( "," pattern )* ","? ;
tuplePattern = "(" pattern "," ")" | "(" pattern ( "," pattern )+ ","? ")" ;
fieldPat     = IDENT ( ":" pattern )? ;

type         = refType | ptrType | pathType | tupleType | fnType | dynType | sliceType | arrayType ;
refType      = "&" LIFETIME? [ "mut" ] type ;
ptrType      = "*" ( "const" | "mut" ) type ;
pathType     = typeIdent ( "::" typeIdent )* ( "::" "<" typeArgs ">" | "<" typeArgs ">" )? ;
typeIdent    = IDENT | "Self" ;
tupleType    = "(" ")" | "(" type ")" | "(" type "," ")" | "(" type ( "," type )* ","? ")" ;
fnType       = "fn" "(" typeArgs? ")" ( "->" type )? ;
dynType      = "dyn" pathType ;
sliceType    = "[" type "]" ;
arrayType    = "[" type ";" expr "]" ;
typeArgs     = typeArg ( "," typeArg )* ","? ;
typeArg      = type | LIFETIME ;
```

A few productions deserve a warning because the parser is more permissive than
the type checker: `methodCall` parses `::<...>` (turbofish) after the method
name, but the type checker rejects generic methods (traits have no generic
methods in the current release); and `break expr` parses even in a `while` or
`for` loop, where the type checker then rejects the value with `E0571`. `CHAR`
is a character literal such as `'a'` or `'\u{4F60}'`;
it is accepted wherever a literal expression or a literal pattern is accepted.

Or-patterns (`orPattern`) and match guards (the optional `if` in `matchArm`) are
fully implemented since 1.1.0: every alternative of an or-pattern is tested, and a
guard filters the arm. Together they allow compact classification:

```ls
fn classify(n: i64) -> String {
    match n {
        0 | 1 => String::from("small"),
        n if n > 10 => String::from("big"),
        _ => String::from("other"),
    }
}

fn main() {
    println!("{} {} {}", classify(1), classify(11), classify(5));
}
```

Output:
```text
small big other
```

## Syntax added in 1.5 to 2.2

The grammar above already contains the productions added for generics, traits,
character literals, modules and imports, slices and str, trait objects,
extern declarations, the 2.1 tuple and unit structs and `mut` parameters, and
the 2.2 arrays, loop labels and lifetime parameters. This section collects
those forms, the turbofish, and the syntax restrictions that the parser and the
item collector enforce.

### Generic parameter lists and bounds

A generic item writes its parameters in angle brackets after its name:
`struct Pair<T>`, `enum Tree<T>`, `fn largest<T>(…)`, `impl<T> Pair<T>`,
`trait Iterator<T>`. Each parameter is an identifier with an optional
`:`-introduced bound list:

* a trait path, with optional type arguments: `T: Greet`, `T: Iterator<i64>`;
* the special `Drop` bound: `T: Drop`;
* the callable form `Fn(A, B) -> C` (the parentheses are part of the bound; the
  spaced `fn(A) -> B` form is a type, not a bound).

Bounds are separated by `+` (`T: Greet + Drop`), a trailing comma is allowed,
and a `>>` that closes two nested argument lists is split into two `>` tokens.
An empty list `<>` is rejected with `E0001`, and generic type aliases are
parsed but rejected with `E0001` (their message says type aliases cannot be
generic); type aliases are not generic.

### Trait declarations and implementations

A trait declaration contains method signatures, and since 2.0 a method may also
carry a default body:

```ebnf
traitItem    = [ "pub" ] "trait" IDENT genericParams? "{" traitFnItem* "}" ;
traitFnItem  = [ "pub" ] "fn" IDENT "(" params? ")" ( "->" type )? ( ";" | block ) ;
```

A signature that ends in `;` is required: every implementation must provide it,
and a missing method is error `E0046`. A method written with a body is a
default: an implementation may override it, and overriding a method that the
trait does not declare is error `E0407`; a method whose signature does not match
the declaration is error `E0053`. Default bodies were added in 2.0.0; see
[Traits](18-traits.md#default-method-bodies). Every method's first parameter
must be a receiver (`self`, `&self` or `&mut self`). `pub` before a trait or a
method is accepted and ignored. The following shapes are rejected with `E0001`:

| Shape | Restriction |
| --- | --- |
| `fn name() -> String;` | trait methods must take a self receiver |
| `fn convert<T>(&self, value: T) -> i64;` | trait methods cannot be generic |
| `trait A: B { … }` | supertraits are not supported |

An implementation writes `impl Trait<Args> for Type { … }`; the `for` clause is
only for trait implementations (inherent impls are `impl Type { … }`) and the
target must be a user struct or enum. Implementations may be generic
(`impl<T> Iterator<T> for VecIter<T>`), and every signature must match the
declaration. `impl Drop`, `impl Copy` and `impl Clone` keep their special
forms (see [Ownership and moves](11-ownership-and-moves.md) and
[Structs, enums and impl](10-structs-enums-and-impl.md#drop-hooks)). Since 2.0 a
trait can also be used as a trait object behind `dyn`; see
[Trait objects](25-trait-objects.md).

### Turbofish

Explicit type arguments are written with the Rust-style turbofish `::<…>`:

* a generic function: `largest::<i64>(values)`;
* a generic associated function: `Pair::<i64>::new(3, 4)` and
  `HashMap::<String, i64>::new()`;
* a generic struct literal: `Pair::<i64> { first: 3, second: 4 }`;
* a method call: `value.method::<i64>()` parses, but trait methods are not
  generic in 2.2.0, so the type checker rejects the turbofish with `E0107`
  (`method get takes 0 generic arguments but 1 was supplied`).

In expression position use the turbofish; in type position the arguments are
written without `::`: `let pair: Pair<i64> = Pair::<i64>::new(1, 2);`.

### Character literals and the `char` type

Version 1.6.0 adds one new token, the character literal (production `CHAR`): a
single Unicode scalar value in single quotes, with the same escape sequences as
a string literal (`'a'`, `'\n'`, `'\u{4F60}'`, `'\''`). The type name
`char` is an ordinary path type, and character literals are accepted in
patterns. There is no other new syntax: `char` values use the existing
expression, pattern and type productions. See [Characters and
Unicode](22-characters-and-unicode.md).

### Trait objects, slices and extern declarations (2.0)

Version 2.0.0 adds three type forms and one declaration form; the grammar above
already shows them.

**Trait objects.** `dyn Trait` is an unsized type, so it appears behind a
pointer: `Box<dyn Greet>`, `Rc<dyn Greet>`, `&dyn Greet`, `&mut dyn Greet`.
A `Box<T>`, `Rc<T>` or `&T` whose `T` implements `Trait` coerces to the
corresponding `dyn` form; the vtable is filled per trait and concrete type.
Object safety is checked with `E0038`, and `==`/`<` on trait objects are error
`E0369`. See [Trait objects](25-trait-objects.md).

**Slices and `str`.** `[T]` and `str` are unsized types used through
references: `&[T]`, `&mut [T]`, `&str`, `&mut str`. Indexing with a range
produces a slice, but the range must sit behind `&` or `&mut`:
`&values[1..3]`, `&values[1..=2]`, `&values[..2]`, `&values[1..]`,
`&values[..]`; on a `String` the same forms produce `&str` (the bracket
production above is `indexOrSlice`). `&Vec<T>` coerces to `&[T]`, `&mut Vec<T>` to `&mut [T]`,
`&String` to `&str` and `&mut String` to `&mut str`. See
[Slices and str](26-slices-and-str.md).

**Extern declarations.** `extern fn name(params) -> Type;` declares a function
with no body. Only the `std` crate may do this — it is how the standard library
connects to compiler intrinsics — and a user crate gets `E0001`. An extern
function is not a value: using its name in expression position is `E0425`. See
[Functions](09-functions.md#extern-functions).

### 2.1 additions

Version 2.1.0 adds three surface forms; each has its own production in the
grammar above:

* **A literal may end in a type suffix** — `42i64`, `1u8`, `1_000_000usize`,
  `1.5f32` — written directly against the last digit. A plain integer literal
  now has type `i32` unless its context asks for another integer type. See
  [Lexical structure](03-lexical-structure.md#integer-literals) and
  [Types](04-types.md#integers).
* **A parameter may be marked `mut`** — `fn count(mut n: i64)` — which allows
  the body to reassign the parameter binding. The argument is still passed by
  value. A `self` parameter cannot be marked `mut`; see
  [Functions](09-functions.md).
* **A struct may be a tuple struct or a unit struct**: `struct Point(i64, i64);`
  with positional fields reached as `.0`, `.1`, or `struct Marker;` with no
  fields and constructed as `Marker`. Named-field structs are unchanged. See
  [Structs, enums and impl](10-structs-enums-and-impl.md#tuple-and-unit-structs).

### 2.2 additions

Version 2.2.0 adds array types and literals, loop labels and lifetime
parameters; the grammar above carries their productions.

* **Array types and literals.** `[T; N]` is a type whose length is an integer
  literal or a path to an integer constant (`[i64; 4]`, `[u8; SIZE]`).
  Expressions may be array literals `[1, 2, 3]`, repeat literals `[0; 4]`, or
  the empty `[]`. Indexing keeps the `postfixExpr` production, and
  `&array[a..b]` still goes through `indexOrSlice`. See
  [Arrays](27-arrays.md).
* **Loop labels.** A loop expression may be prefixed with a lifetime token and a
  colon: `'outer: loop { … }`, `'outer: while cond { … }`,
  `'outer: for x in values { … }`, and `'outer: while let Some(x) = … { … }`.
  `break` and `continue` accept the same label (`break 'outer;`,
  `continue 'outer;`). The colon is required; a missing colon or a label before
  a non-loop item is error `E0001`, and an unknown label is `E0426`. See
  [Loop labels](28-loop-labels.md).
* **Lifetime parameters and reference fields.** A reference field needs no
  lifetime parameter: `struct View { data: &[i64] }` is a complete declaration.
  The older form may declare a lifetime (`struct View<'a> { data: &'a [i64] }`)
  and write it on the field and on an impl block
  (`impl<'a> View<'a> { … }`). A lifetime parameter cannot carry bounds; a
  `'static` field is rejected. See [Lifetimes](29-lifetimes.md).

`break` with a value (`break 'outer 5;`) still parses — the grammar keeps
`break expr?`. Since 2.4.0 the value is meaningful: a `loop` expression takes
the type of its `break` values, a bare `break` contributes `()`, a value in a
`break` inside `while` or `for` is error `E0571`, and a value after `continue`
is error `E0308` (see
[Statements and control flow](08-statements-and-control-flow.md#break-and-continue)).
The eleven item kinds are unchanged.

### `Self` in expression position

Inside an `impl` block, `Self` names the implementing type. Besides `-> Self`
and parameter types it can construct values: `Self { field: value }` and
`Self::new(args)`; both work in generic and non-generic impls.

### Modules and files

A module is declared with `mod`. The external form loads a file; the inline form
declares the module in place. The following two-file program is one crate:

```ls,tree
--- main.ls
mod geometry {
    pub fn area(width: f64, height: f64) -> f64 {
        width * height
    }
}

mod math;

use crate::math::{double, triple as times_three};

fn main() {
    println!("{}", double(21));
    println!("{}", times_three(14));
    println!("{}", geometry::area(2.0, 3.0));
}
--- math.ls
pub fn double(value: i64) -> i64 {
    value * 2
}

pub fn triple(value: i64) -> i64 {
    value * 3
}
```

Output:
```text
42
42
6
```

For `mod math;` the loader looks for `math.ls` and `math/mod.ls` next to the
declaring file; inline modules nest and can contain items of every kind. The
root file is the root module of the crate. See
[Modules](23-modules.md#external-modules-and-files).

### `use` declarations

`use` imports names into the current module. A path may be a single name, a
chained path, a group, or an alias, and its first segment must be `crate`,
`self`, `super` or a dependency package name. The previous example imports
`double` and a renamed `triple` in one group; the other forms look like this:
`use crate::geometry::area;` (chained path), `use crate::math::*;` (a glob: it
parses, but the resolver rejects it with `E0432`), and `pub use util::triple;`
(a re-export). An import binds the last path segment, or its alias, in the
current module. See [Modules](23-modules.md#imports-with-use).

### Visibility

Every item and every struct field is private by default; `pub`, `pub(crate)`,
`pub(super)` and `pub(in path)` widen the visibility, and the path in
`pub(in path)` must name an ancestor module. `pub` on an `impl` block or a trait
method is accepted and ignored. See [Modules](23-modules.md#visibility).

### `?` after block-like expressions

The postfix `?` operator may follow any expression, including block-like ones
(`if`/`else`, `match`, and plain blocks). Parentheses are optional; wrapping a
block-like operand usually reads better:

```ls
fn parse(flag: bool) -> Result<i64, String> {
    let value = (if flag { Ok(1) } else { Err(String::from("no")) })?;
    Ok(value + 1)
}

fn main() {
    println!("{:?}", parse(true));
    println!("{:?}", parse(false));
}
```

Output:
```text
Ok(2)
Err("no")
```

## What next

* Every token and literal, including the new keywords: [Lexical structure](03-lexical-structure.md).
* Splitting a program across files: [Modules](23-modules.md).
* Building a package with dependencies: [Packages](24-packages.md).
* What the type checker knows about types: [Types](04-types.md).
* Define your own data: [Structs, enums and impl](10-structs-enums-and-impl.md).
* Function values and recursion: [Functions](09-functions.md).
* Sharing values of unknown concrete type: [Trait objects](25-trait-objects.md).
* Borrowed sequences and text: [Slices and str](26-slices-and-str.md).
