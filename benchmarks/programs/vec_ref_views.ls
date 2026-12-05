fn main() {
    let n: i64 = 4000000;
    let capacity: usize = n as usize;
    let mut values: Vec<i64> = Vec::with_capacity(capacity);
    let mut i: i64 = 0;
    while i < n {
        values.push(i);
        i += 1;
    }
    let mut views: Vec<&i64> = Vec::with_capacity(capacity);
    for value in &values {
        views.push(value);
    }
    let mut checksum: i64 = 0;
    let mut index: usize = 0;
    while index < views.len() {
        checksum += *views[index];
        index += 1;
    }
    let mut sum: i64 = 0;
    for view in &views {
        sum += **view;
    }
    let last = views.pop();
    checksum += *last.unwrap();
    println!("checksum={},{}", checksum, sum);
}
