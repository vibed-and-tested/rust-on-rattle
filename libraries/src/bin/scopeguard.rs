fn main() {
    let _last = scopeguard::guard(1, |n| println!("last {}", n));
    println!("first");
}
