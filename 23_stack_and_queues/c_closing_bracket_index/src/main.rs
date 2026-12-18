// C. Closing Bracket Index
// https://codeforces.com/group/DNruwPkRNA/contest/741273/problem/C
//
// Input
//   Line 1: s (lowercase letters and parentheses, 1 <= |s| <= 2e5)
//   Line 2: p (0-indexed position where s[p] == '(')

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let s = it.next().expect("missing string").clone();
    let p: usize = it.next().expect("missing p").parse().unwrap();

    let _ = (&s, p);

    // TODO: solve
}
