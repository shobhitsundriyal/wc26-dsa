// C. Print All Paths I
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/C
//
// Input
//   Line 1: n m (1 <= n, m <= 10)

use std::io::{self, BufRead};

fn movement(step_x: u16, step_y: u16, curr: &mut Vec<char>, ans: &mut Vec<Vec<u16>>, target_x: u16, target_y: u16) {
    if target_x == step_x && target_y == step_y {
        // ans.push(curr.clone());
        curr.iter().for_each(|e| print!("{e}"));
        println!();
        return;
    }
    if target_y < step_y ||  target_x < step_x {
        return;
    }
    

    curr.push('R');
    movement(step_x, step_y+1, curr, ans, target_x, target_y);
    curr.pop();   
    curr.push('D');
    movement(step_x+1, step_y, curr, ans, target_x, target_y);
    curr.pop();   
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n m
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: u16 = first.next().unwrap().parse().unwrap();
    let m: u16 = first.next().unwrap().parse().unwrap();

    let mut ans: Vec<Vec<u16>> = vec![];
    let mut curr: Vec<char> = vec![];

    movement(1, 1, &mut curr, &mut ans, n, m);
}
