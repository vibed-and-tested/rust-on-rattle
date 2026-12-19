trait Animal {
    fn legs(&self) -> u32;
}

struct Dog;
struct Bird;

impl Animal for Dog {
    fn legs(&self) -> u32 { 4 }
}

impl Animal for Bird {
    fn legs(&self) -> u32 { 2 }
}

fn pair<A: Animal, B: Animal>(a: &A, b: &B) -> u32 {
    a.legs() + b.legs()
}

fn main() {
    println!("{}", pair(&Dog, &Bird));
}
