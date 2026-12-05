// v2.6: borrowed views stored in the supported owned containers.
struct View<'a> {
    items: Vec<&'a String>,
    first: Option<&'a String>,
    pair: Result<&'a String, i64>,
}

fn first_of<'a>(items: &'a Vec<&'a String>) -> Option<&'a String> {
    items.first()
}

fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");
    let v: Vec<&String> = vec![&a, &b];
    let mut w: Vec<&String> = Vec::new();
    w.push(&a);
    w.insert(0, &b);
    println!("{} {}", v.len(), w.len());
    println!("{}", v[0].len());
    let mut popped = vec![&a];
    let p = popped.pop().unwrap();
    println!("{}", p.len());
    let mut removable = vec![&a, &b];
    let r = removable.remove(1);
    println!("{}", r.len());
    let boxed: Box<&String> = Box::new(&a);
    println!("{}", boxed.get().len());
    let arr: [&String; 2] = [&a, &b];
    println!("{}", arr[0].len());
    let opt: Option<&String> = Some(&a);
    println!("{}", opt.unwrap().len());
    let res: Result<&String, i64> = Ok(&a);
    println!("{}", res.unwrap().len());
    let nested: Vec<Option<&String>> = vec![Some(&a), None];
    for item in nested {
        if let Some(text) = item {
            println!("{}", text.len());
        }
    }
    let view = View { items: vec![&a], first: Some(&b), pair: Ok(&a) };
    println!("{} {} {}", view.items.len(), view.first.unwrap().len(), view.pair.unwrap().len());
    let borrowed = first_of(&v);
    println!("{}", borrowed.unwrap().len());
    let mut total = 0;
    for item in &v {
        total = total + item.len() as i64;
    }
    println!("{}", total);
    let words = vec!["one", "three"];
    println!("{} {}", words.len(), words[0].len());
    let mut cleared = vec![&a];
    cleared.clear();
    println!("{}", cleared.len());
}
