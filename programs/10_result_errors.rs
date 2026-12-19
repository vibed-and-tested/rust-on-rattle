#[derive(Debug)]
enum MathError {
    DivideByZero,
}

fn divide(a: i32, b: i32) -> Result<i32, MathError> {
    if b == 0 { Err(MathError::DivideByZero) } else { Ok(a / b) }
}

fn both(a: i32, b: i32, c: i32) -> Result<i32, MathError> {
    let first = divide(a, b)?;
    divide(first, c)
}

fn main() {
    println!("{:?}", both(100, 5, 2));
    println!("{:?}", both(100, 0, 2));
}
