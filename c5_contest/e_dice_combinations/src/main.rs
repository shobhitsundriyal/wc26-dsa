// E. Dice Combinations
// Contest V starter code:
// https://gist.github.com/DhruvPasricha/2e341a970246b18adf400e0ba3f274f7
//
// Input
//   Line 1: k

use std::io::{self, BufRead};

fn dice(curr: &mut Vec<u8> , n: u8, curr_sum: u8){
    if curr_sum > n {
        return;
    }
    if curr_sum == n {
        curr.iter().for_each(|e| print!("{} ",e));
        println!();
        return;
    }

    for i in 1..=6{
        curr.push(i);
        dice(curr, n, curr_sum + i);
        curr.pop();
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: k
    let first = lines.next().expect("missing first line").unwrap();
    let k: u8 = first.trim().parse().unwrap();

    let mut curr: Vec<u8> = vec![];
    dice(&mut curr, k , 0);
}
