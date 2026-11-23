// B. Count Zeroes
// Contest V starter code:
// https://gist.github.com/DhruvPasricha/2e341a970246b18adf400e0ba3f274f7
//
// Input
//   Line 1: n (long long)

use std::{io::{self, BufRead}, process::exit};

fn count_zero(num: i64) -> i64 {
    if num==0 {
        return 0;
    }
    let mut curr_count = 0;
    if num %10 ==0 {
        curr_count += 1;
    }
    curr_count + count_zero( num/10)
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: i64 = first.trim().parse().unwrap();

    if n==0{
        print!("1");
        exit(0);
    }

    println!("{}", count_zero(n))
}
