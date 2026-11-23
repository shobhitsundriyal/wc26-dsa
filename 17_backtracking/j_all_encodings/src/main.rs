// J. All Encodings
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/J
//
// Input
//   Line 1: s (1 <= |s| <= 10, digits 1..9)

use std::io::{self, BufRead};

fn encodings(s: &String, i: usize, curr: &mut Vec<String>, ans: &mut Vec<Vec<String>>) {
    if i >= s.len(){
        let mut flag = true;
        curr.iter().for_each(|e| {
            let num: u8 = e.parse().unwrap();
            if num > 26 {
                flag = false;
                // println!("set false");
            }
        });
        if flag {
            ans.push(curr.clone());
        }
        
        return;
    }

    curr.push(s.chars().nth(i).unwrap().to_string());
    encodings(s, i+1, curr, ans);
    curr.pop();
    
    if i + 1 < s.len() {
        curr.push(s.chars().nth(i).unwrap().to_string() + &s.chars().nth(i+1).unwrap().to_string());
        encodings(s, i+2, curr, ans);
        curr.pop();
    }
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: s
    let s = lines
        .next()
        .expect("missing first line")
        .unwrap()
        .trim()
        .to_string();
    let mut curr: Vec<String> = vec![];
    let mut ans: Vec<Vec<String>> = vec![];

    encodings(&s, 0, &mut curr, &mut ans);

    println!("{}", ans.len());
    ans.iter().for_each(|curr_ans| {
        curr_ans.iter().for_each(|e| {
            let number: u8 = e.parse().unwrap();
            let code = (97 + number - 1) as char;
            print!("{code}");
        });
        println!();
    });
}
