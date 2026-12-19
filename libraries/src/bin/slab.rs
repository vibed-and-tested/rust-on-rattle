fn main() {
    let mut s = slab::Slab::new();
    let a = s.insert(10);
    let b = s.insert(20);
    s.remove(a);
    println!("{} {} {}", s[b], s.len(), s.contains(a));
}
