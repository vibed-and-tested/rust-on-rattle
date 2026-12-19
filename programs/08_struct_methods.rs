struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn fits(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

fn main() {
    let a = Rectangle { width: 6, height: 4 };
    let b = Rectangle { width: 2, height: 3 };
    println!("{} {}", a.area(), a.fits(&b));
}
