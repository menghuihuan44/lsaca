// A generic user type instantiated with an Rc that holds a reference stays E0498.
struct Holder<T> {
    value: T,
}

fn main() {
    let number = 1;
    let cell = Rc::new(&number);
    let holder: Holder<Rc<&i64>> = Holder { value: cell };
    println!("{}", *holder.value);
}
