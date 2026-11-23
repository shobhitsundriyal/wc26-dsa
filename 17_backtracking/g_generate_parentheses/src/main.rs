// G. Generate Parentheses
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/G
//
// Input
//   Line 1: n (1 <= n <= 10)

use std::io::{self, BufRead};

fn is_bracket_valid(curr: &mut Vec<char>) -> bool {
    let mut temp: Vec<char> = vec![];
    // let cur = curr.clone();

    for ch in curr {
        if *ch == '(' {
            temp.push(*ch);
        } else {
            if temp.is_empty(){
                return false;
            }
            temp.pop();
        }
    }
    // println!("{:?} : {:?}",temp, cur);
    temp.is_empty()
}

fn parenthesis(i: usize, n: usize, curr: &mut Vec<char>, ans: &mut Vec<Vec<char>>) {
    // println!("{}: {} : {:?}", i,n, curr);
    if i== 2*n {
        if is_bracket_valid(curr) {
            ans.push(curr.clone());
        }
        return;
    }

    curr.push('(');
    parenthesis(i+1, n, curr, ans);
    curr.pop();

    curr.push(')');
    parenthesis(i+1, n, curr, ans);
    curr.pop();

}

// no need for is_bracket_valid
fn parenthesis_optimized(open: usize, close: usize, n: usize, curr: &mut Vec<char>, ans: &mut Vec<Vec<char>>) {
    if open == n && close == n {
        ans.push(curr.clone());
        return;
    }

    if open < n {
        curr.push('(');
        parenthesis_optimized(open+1, close, n, curr, ans);
        curr.pop();
    }

    if open > close {
        curr.push(')');
        parenthesis_optimized(open, close+1, n, curr, ans);
        curr.pop();
    }

}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    let mut curr: Vec<char> = vec![];
    let mut ans: Vec<Vec<char>> = vec![];

    // parenthesis(0, n, &mut curr, &mut ans);
    parenthesis_optimized(0, 0, n, &mut curr, &mut ans);

    println!("{}", ans.len());
    ans.iter().for_each(|sub| {
        sub.iter().for_each(|e| print!("{e}"));
        println!();
    });
}
