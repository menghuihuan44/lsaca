// A Vec of mutable slice references is still rejected in v2.6: only shared
// references may be stored in owned containers.
struct Holder<'a> {
    values: Vec<&'a mut [i64]>,
}

fn main() {
}
