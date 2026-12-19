fn first(items: &[i32]) -> i32 {
    if items.is_empty() {
        return 0;
    }
    // In bounds, because the slice isn't empty.
    unsafe { *items.as_ptr() }
}

fn main() {
    println!("{} {}", first(&[7, 8]), first(&[]));
}
