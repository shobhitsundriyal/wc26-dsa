// H. Keypad Combinations
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/H
//
// Input
//   Line 1: s (1 <= |s| <= 8, digits 2..9)

use std::{collections::HashMap, io::{self, BufRead}};

fn encodings(i: usize, s: &String, curr: &mut Vec<char>, ans: &mut Vec<Vec<char>>, choices_map: &HashMap<char, &str>) {
    if i == s.len(){
        ans.push(curr.clone());
        return;
    }

    let current_number = s.chars().nth(i).unwrap();
    let choices = *choices_map.get(&current_number).unwrap();
    for ch in choices.chars() {
        curr.push(ch);
        encodings(i+1, s, curr, ans, choices_map);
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

    let choices = HashMap::from([
        ('2', "abc"),
        ('3', "def"),
        ('4', "ghi"),
        ('5', "jkl"),
        ('6', "mno"),
        ('7', "pqrs"),
        ('8', "tuv"),
        ('9', "wxyz"),
    ]);

    let mut curr: Vec<char> = vec![];
    let mut ans: Vec<Vec<char>> = vec![];

    encodings(0, &s, &mut curr, &mut ans, &choices);

    println!("{}", ans.len());
    ans.iter().for_each(|curr_ans| {
        curr_ans.iter().for_each(|e| {
            print!("{e}");
        });
        println!();
    });
}
