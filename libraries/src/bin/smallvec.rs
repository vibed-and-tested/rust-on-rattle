use smallvec::SmallVec;

fn main() {
    let mut v: SmallVec<[i32; 2]> = SmallVec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("{} {}", v.len(), v.spilled());
}
