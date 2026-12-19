use either::Either;

fn pick(left: bool) -> Either<i32, &'static str> {
    if left { Either::Left(5) } else { Either::Right("r") }
}

fn main() {
    println!("{:?} {:?}", pick(true).left(), pick(false).right());
}
