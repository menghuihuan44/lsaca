// v2.8: shared references stored as HashMap values.
struct Holder<'a> {
    map: HashMap<String, &'a String>,
}

fn put<'a>(map: &mut HashMap<String, &'a String>, key: String, value: &'a String) {
    map.insert(key, value);
}

fn make<'a>(value: &'a String) -> HashMap<String, &'a String> {
    let mut map: HashMap<String, &'a String> = HashMap::new();
    map.insert(String::from("made"), value);
    return map;
}

fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");
    let mut map: HashMap<String, &String> = HashMap::new();
    map.insert(String::from("a"), &a);
    map.insert(String::from("b"), &b);
    println!("{}", map.len());
    let key = String::from("a");
    println!("{}", map.get(&key).unwrap().len());
    let from: HashMap<String, &String> = HashMap::from(vec![(String::from("c"), &a)]);
    println!("{}", from.len());
    let mut holder = Holder { map: HashMap::new() };
    put(&mut holder.map, String::from("h"), &b);
    println!("{}", holder.map.len());
    let made = make(&a);
    println!("{}", made.len());
    let mut nested: Vec<HashMap<String, &String>> = Vec::new();
    nested.push(HashMap::from(vec![(String::from("n"), &b)]));
    println!("{}", nested[0].len());
    let mut total = 0;
    for value in map.values() {
        total = total + value.len() as i64;
    }
    println!("{}", total);
    let removed = map.remove(String::from("a"));
    println!("{} {}", removed.unwrap().len(), map.len());
    let old = map.insert(String::from("b"), &a);
    println!("{}", old.unwrap().len());
    map.clear();
    println!("{}", map.len());
}