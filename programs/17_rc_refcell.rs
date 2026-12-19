use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(1));
    let other = Rc::clone(&shared);
    *other.borrow_mut() += 41;
    println!("{} {}", shared.borrow(), Rc::strong_count(&shared));
}
