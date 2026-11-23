// A. Climb Stairs - I
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/A
//
// Input
//   Line 1: n (1 <= n <= 20)

use std::io::{self, BufRead};
fn climb(step: usize, curr: &mut Vec<u8>, ans: &mut Vec<Vec<u8>>, target: usize) {
        if target == step {
            ans.push(curr.clone());
            // println!("{:?}", curr);
            return;
        }
        if target < step {
            return;
        }
        curr.push(1);
        climb(step+1, curr, ans, target);
        curr.pop();

        curr.push(2);
        climb(step+2, curr, ans, target);
        curr.pop();        
    }

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let mut ans: Vec<Vec<u8>> = vec![];
    let mut curr: Vec<u8> = vec![];

    climb(0, &mut curr, &mut ans, n);
    ans.iter().for_each(|cur| {
        cur.iter().for_each(|e| print!("{e} "));
        println!()
    });
}
