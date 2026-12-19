fn main() {
    let n = 100;
    let mut prime = vec![true; n + 1];
    prime[0] = false;
    prime[1] = false;
    let mut i = 2;
    while i * i <= n {
        if prime[i] {
            let mut j = i * i;
            while j <= n {
                prime[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    let mut count = 0;
    for p in &prime {
        if *p {
            count += 1;
        }
    }
    println!("{}", count);
}
