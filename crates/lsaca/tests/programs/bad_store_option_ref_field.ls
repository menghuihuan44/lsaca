// A 'static reference cannot be stored in a field (E0498).
struct Maybe {
    value: Option<&'static i64>,
}

fn main() {
    let number = 1;
    let maybe = Maybe { value: Some(&number) };
    match maybe.value {
        Some(value) => println!("{}", *value),
        None => {}
    }
}
