enum Shape {
    Square(u32),
    Rectangle { width: u32, height: u32 },
    Empty,
}

fn area(shape: &Shape) -> u32 {
    match shape {
        Shape::Square(side) => side * side,
        Shape::Rectangle { width, height } => width * height,
        Shape::Empty => 0,
    }
}

fn main() {
    let shapes = [Shape::Square(3), Shape::Rectangle { width: 2, height: 5 }, Shape::Empty];
    let mut total = 0;
    for s in &shapes {
        total += area(s);
    }
    println!("{}", total);
}
