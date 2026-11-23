// D. Magical Digit
// Contest V starter code:
// https://gist.github.com/DhruvPasricha/2e341a970246b18adf400e0ba3f274f7
//
// Input
//   Line 1: n (long long)

use std::io::{self, BufRead};
fn sum_digits(mut n: i64) -> i64 {
    if n < 10 {
        return n;
    }
    let mut sum = 0;
    while n > 0 {
        sum += n%10;
        n /= 10;
    }

    sum_digits(sum)
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: i64 = first.trim().parse().unwrap();

    println!("{}", sum_digits(n));
}
