fn main() {
    let offset = 10;
    let total: i32 = (1..=10).filter(|x| x % 2 == 0).map(|x| x * x + offset).sum();
    println!("{}", total);
}
