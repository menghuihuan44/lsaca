// A user type that carries references is not a storage payload (E0498).
struct Holder<T> {
    value: T,
}

struct Row<'a> {
    value: &'a i64,
}

fn main() {
    let number = 1;
    let holder: Holder<Row> = Holder { value: Row { value: &number } };
    println!("{}", *holder.value.value);
}
