use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for word in "a b a c a b".split(' ') {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("{} {} {}", counts["a"], counts["b"], counts["c"]);
}
