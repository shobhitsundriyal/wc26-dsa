// B. Climb Stairs - II
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/B
//
// Input
//   N (1 <= N <= 15) — number of stairs
//   K (1 <= K <= N) — maximum jump allowed
//   (N and K may appear on the same line or on separate lines.)

use std::io::{self, BufRead};

fn climb(step: u16, curr: &mut Vec<u16>, ans: &mut Vec<Vec<u16>>, target: u16, k: u16) {
        if target == step {
            ans.push(curr.clone());
            // println!("{:?}", curr);
            return;
        }
        if target < step {
            return;
        }
        for i in 1..=k {
            curr.push(i);
            climb(step+i, curr, ans, target, k);
            curr.pop();       
        }
    }

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Read N and K, across one or more lines.
    let mut tokens: Vec<String> = Vec::new();
    while tokens.len() < 2 {
        let line = lines.next().expect("missing first line").unwrap();
        tokens.extend(line.split_whitespace().map(|t| t.to_string()));
    }

    let n: u16 = tokens[0].parse().unwrap();
    let k: u16 = tokens[1].parse().unwrap();

    let mut ans: Vec<Vec<u16>> = vec![];
    let mut curr: Vec<u16> = vec![];

    climb(0, &mut curr, &mut ans, n, k);
    ans.iter().for_each(|cur| {
        cur.iter().for_each(|e| print!("{e} "));
        println!()
    });
}
