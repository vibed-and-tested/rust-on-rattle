fn reverse(text: &str) -> String {
    text.chars().rev().collect()
}

fn main() {
    let mut s = String::from("rattle");
    s.push_str(" snake");
    println!("{} {}", reverse(&s), s.len());
}
