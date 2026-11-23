// A. Zig-Zag Array
// Contest V starter code:
// https://gist.github.com/DhruvPasricha/2e341a970246b18adf400e0ba3f274f7
//
// Input
//   Line 1: n
//   Line 2: n integers a1 .. an

use std::io::{self, BufRead};

fn zigzag (arr: &[i64], i: usize, n:usize) {
    if n == 0 {
        print!("{} ", arr[n]);
        return;
    }

    print!("{} ", arr[n]);
    zigzag(arr, i, n-1);
    print!("{} ", arr[n]);


}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Line 2 (and any following lines, in case it wraps): the n values.
    let mut a: Vec<i64> = Vec::with_capacity(n);
    while a.len() < n {
        let line = lines.next().expect("not enough array values").unwrap();
        a.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    // let mut curr = vec![];

    zigzag(&a, 0, n-1);
}
