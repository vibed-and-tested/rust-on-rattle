fn main() {
    for word in shlex::split("a 'b c' d").unwrap() {
        println!("{}", word);
    }
}
