// v2.8 benchmark: borrow every element of a Vec<i64> through a HashMap value.
fn main() {
    let n = 1000000i64;
    let mut values: Vec<i64> = Vec::new();
    let mut i = 0i64;
    while i < n {
        values.push(i * 3 - 7);
        i = i + 1;
    }

    let mut map: HashMap<i64, &i64> = HashMap::new();
    let mut j = 0i64;
    while j < n {
        map.insert(j, &values[j as usize]);
        j = j + 1;
    }

    let mut sum = 0i64;
    let mut k = 0i64;
    while k < n {
        sum = sum + **map.get(&k).unwrap();
        k = k + 1;
    }

    let mut total = 0i64;
    for value in map.values() {
        total = total + **value;
    }
    println!("checksum={},{}", sum, total);
}
