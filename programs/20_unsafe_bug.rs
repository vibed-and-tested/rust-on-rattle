// Wrong on purpose: rustc accepts this, but it reads past the end of an empty slice.
fn first(items: &[i32]) -> i32 {
    unsafe { *items.as_ptr() }
}

fn main() {
    println!("{}", first(&[7, 8]));
}
