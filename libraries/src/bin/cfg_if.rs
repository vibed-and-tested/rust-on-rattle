cfg_if::cfg_if! {
    if #[cfg(target_os = "linux")] {
        fn name() -> &'static str { "linux" }
    } else {
        fn name() -> &'static str { "other" }
    }
}

fn main() {
    println!("{}", name());
}
