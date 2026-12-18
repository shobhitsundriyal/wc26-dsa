// A. Print Linked List Elements
// https://codeforces.com/group/DNruwPkRNA/contest/739812/problem/A
//
// Input (template driver)
//   Line 1: n (0 <= n <= 1e5)
//   Next: n integers (node values)
//
// Output
//   v1 -> v2 -> ... -> vk -> X
//   (an empty list prints just "X")

use std::io::{self, BufRead};

/// A node of a singly linked list.
///
/// `next: Option<Box<Node>>` is the Rust way of writing `Node* next`.
/// - `Box<Node>` puts the next node on the heap (so the list can grow).
/// - `Option<...>` represents the null pointer; `None` means "end of list".
#[derive(Debug)]
struct Node {
    value: i64,
    next: Option<Box<Node>>,
}

/// Build a linked list from `values`, keeping the given order.
///
/// This appends each new node at the tail in O(1) by keeping a mutable
/// reference to the `next` slot where the next node must be attached.
fn build_list(values: &[i64]) -> Option<Box<Node>> {
    let mut head: Option<Box<Node>> = None;

    // `tail` points to the `next` field of the current last node.
    // Initially it points to `head`, because the first node fills `head`.
    let mut tail = &mut head;

    for &value in values {
        let node = Box::new(Node { value, next: None }); 
        *tail = Some(node); // attach the new node
        // Move `tail` to the new node's `next` field for the next iteration.
        tail = &mut tail.as_mut().unwrap().next;
    }

    head
}

/// Print the list as `v1 -> v2 -> ... -> vk -> X` (or just `X` if empty).
fn print_list(head: &Option<Box<Node>>) {
    let mut out = String::new();

    // Traverse by reference so the list is not consumed.
    let mut current = head.as_ref();
    while let Some(node) = current {
        out.push_str(&node.value.to_string());
        out.push_str(" -> ");
        current = node.next.as_ref();
    }

    out.push('X');
    println!("{}", out);
}

fn main() {
    let stdin = io::stdin();
    let mut tokens: Vec<String> = Vec::new();
    for line in stdin.lock().lines() {
        tokens.extend(line.unwrap().split_whitespace().map(|t| t.to_string()));
    }

    let mut it = tokens.iter();
    let n: usize = it.next().expect("missing n").parse().unwrap();
    let a: Vec<i64> = (0..n)
        .map(|_| it.next().expect("missing node value").parse().unwrap())
        .collect();

    let head = build_list(&a);
    print_list(&head);
}
