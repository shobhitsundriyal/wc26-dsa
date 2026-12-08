// K. Design Linked List
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/K
//
// Input (template driver)
//   Line 1: n (initial list length)
//   Next: n integers (initial values)
//   Then: q (number of operations)
//   Next q lines: one operation each
//     0 index          -> get(index)
//     1 val            -> addAtHead(val)
//     2 val            -> addAtTail(val)
//     3 index val      -> addAtIndex(index, val)
//     4 index          -> deleteAtIndex(index)

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();

    let n: usize = it.next().expect("missing n").parse().unwrap();
    let initial: Vec<i64> = (0..n)
        .map(|_| it.next().expect("missing initial value").parse().unwrap())
        .collect();

    let q: usize = it.next().expect("missing q").parse().unwrap();
    let mut ops: Vec<(u8, Vec<i64>)> = Vec::with_capacity(q);

    for _ in 0..q {
        let kind: u8 = it.next().expect("missing operation type").parse().unwrap();
        let argc = match kind {
            0 | 1 | 2 | 4 => 1,
            3 => 2,
            _ => 0,
        };
        let args: Vec<i64> = (0..argc)
            .map(|_| it.next().expect("missing operation argument").parse().unwrap())
            .collect();
        ops.push((kind, args));
    }

    let _ = (&initial, &ops);

    // TODO: solve (MyLinkedList)
}
