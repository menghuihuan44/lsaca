// A generic user type instantiated with an unsupported payload stays E0498.
struct Holder<T> {
    value: T,
}

fn main() {
    let text = String::from("name");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("k"), &text);
    let holder: Holder<HashMap<String, &String>> = Holder { value: map };
    println!("{}", holder.value.len());
}
