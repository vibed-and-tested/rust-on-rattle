fn sort(items: &mut [i32]) {
    let n = items.len();
    for i in 0..n {
        for j in 0..n - 1 - i {
            if items[j] > items[j + 1] {
                items.swap(j, j + 1);
            }
        }
    }
}

fn main() {
    let mut items = [5, 2, 9, 1, 7];
    sort(&mut items);
    for x in &items {
        println!("{}", x);
    }
}
