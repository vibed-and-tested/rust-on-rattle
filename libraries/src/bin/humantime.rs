fn main() {
    println!("{}", humantime::parse_duration("2min 5s").unwrap().as_secs());
}
