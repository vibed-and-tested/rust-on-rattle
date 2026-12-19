bitflags::bitflags! {
    struct Access: u32 {
        const READ = 1;
        const WRITE = 2;
    }
}

fn main() {
    let a = Access::READ | Access::WRITE;
    println!("{} {}", a.bits(), a.contains(Access::WRITE));
}
