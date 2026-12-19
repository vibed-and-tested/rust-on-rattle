enum List {
    Node(i32, Box<List>),
    End,
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            List::Node(value, rest) => value + rest.sum(),
            List::End => 0,
        }
    }
}

fn main() {
    let list = List::Node(1, Box::new(List::Node(2, Box::new(List::Node(3, Box::new(List::End))))));
    println!("{}", list.sum());
}
