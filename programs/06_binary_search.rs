fn search(items: &[i32], wanted: i32) -> Option<usize> {
    let mut low = 0;
    let mut high = items.len();
    while low < high {
        let mid = low + (high - low) / 2;
        if items[mid] == wanted {
            return Some(mid);
        } else if items[mid] < wanted {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    None
}

fn main() {
    let items = [1, 3, 5, 7, 9, 11];
    match search(&items, 7) {
        Some(i) => println!("found at {}", i),
        None => println!("missing"),
    }
    println!("{}", search(&items, 4).is_none());
}
