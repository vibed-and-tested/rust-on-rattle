use arrayvec::ArrayVec;

fn main() {
    let mut v = ArrayVec::<i32, 4>::new();
    v.push(3);
    v.push(4);
    println!("{} {:?} {}", v.len(), v.pop(), v.is_full());
}
