use std::hash::Hasher;

fn main() {
    let mut h = fnv::FnvHasher::default();
    h.write(b"hello");
    println!("{}", h.finish());
}
