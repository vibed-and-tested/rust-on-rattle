use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

fn main() {
    println!("{}", utf8_percent_encode("a b/c", NON_ALPHANUMERIC));
}
