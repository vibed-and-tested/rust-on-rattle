trait Speak {
    fn word(&self) -> &str;
}

struct Cat;
struct Cow;

impl Speak for Cat {
    fn word(&self) -> &str { "meow" }
}

impl Speak for Cow {
    fn word(&self) -> &str { "moo" }
}

fn main() {
    let animals: Vec<Box<dyn Speak>> = vec![Box::new(Cat), Box::new(Cow)];
    for a in &animals {
        println!("{}", a.word());
    }
}
