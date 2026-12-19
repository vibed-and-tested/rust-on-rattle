fn main() {
    let mut r = fastrand::Rng::with_seed(7);
    let x = r.u32(0..10);
    println!("{} {}", x < 10, r.u64(..) == r.u64(..));
}
