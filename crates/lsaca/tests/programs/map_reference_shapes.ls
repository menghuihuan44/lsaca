// v2.8: the nested storage shapes a HashMap value may hold.
struct Row<'a> {
    value: &'a String,
}

fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");

    let mut lists: HashMap<String, Vec<&String>> = HashMap::new();
    lists.insert(String::from("v"), vec![&a, &b]);
    println!("{} {}", lists.len(), lists.get(&String::from("v")).unwrap().len());

    let mut rows: HashMap<String, Row> = HashMap::new();
    rows.insert(String::from("r"), Row { value: &a });
    println!("{} {}", rows.len(), rows.get(&String::from("r")).unwrap().value.len());

    let mut pairs: HashMap<String, (&String, i64)> = HashMap::new();
    pairs.insert(String::from("p"), (&b, 7));
    let pair = pairs.get(&String::from("p")).unwrap();
    println!("{} {}", pair.0.len(), pair.1);

    let mut nested: HashMap<String, HashMap<String, &String>> = HashMap::new();
    let mut inner: HashMap<String, &String> = HashMap::new();
    inner.insert(String::from("i"), &a);
    nested.insert(String::from("n"), inner);
    println!("{} {}", nested.len(), nested.get(&String::from("n")).unwrap().len());
}
