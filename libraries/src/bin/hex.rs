fn main() {
    let s = hex::encode(b"kiwi");
    println!("{} {}", s, hex::decode(&s).unwrap().len());
}
