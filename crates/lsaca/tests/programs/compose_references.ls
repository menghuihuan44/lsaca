// v2.7: references composed through user types, tuples and closure captures.
struct Row<'a> {
    value: &'a String,
}

struct Table<'a> {
    rows: Vec<Row<'a>>,
    first: Option<&'a String>,
    pair: (&'a String, i64),
}

enum View<'a> {
    One(&'a String),
    Empty,
}

fn first_length(table: &Table) -> i64 {
    table.rows[0].value.len() as i64
}

fn main() {
    let a = String::from("alpha");
    let b = String::from("beta");
    let table = Table {
        rows: vec![Row { value: &a }, Row { value: &b }],
        first: Some(&a),
        pair: (&b, 2),
    };
    println!("{} {} {}", table.rows.len(), first_length(&table), table.pair.0.len());
    println!("{} {}", table.first.unwrap().len(), table.pair.1);
    let rows = vec![Row { value: &a }];
    let mut total = 0;
    for row in &rows {
        total = total + row.value.len() as i64;
    }
    println!("{}", total);
    let tuple: Vec<(&String, i64)> = vec![(&a, 1), (&b, 2)];
    println!("{} {} {}", tuple.len(), tuple[0].0.len(), tuple[1].1);
    let view = View::One(&a);
    match view {
        View::One(value) => println!("{}", value.len()),
        View::Empty => println!("empty"),
    }
    let owned = vec![String::from("one"), String::from("three")];
    let views: Vec<&String> = owned.iter().collect();
    println!("{} {} {}", views.len(), views[0].len(), views[1].len());
    let measure = || a.len();
    println!("{}", measure());
}
