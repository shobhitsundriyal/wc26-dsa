// D. Print All Paths II
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/D
//
// Input
//   Line 1: n m (1 <= n, m <= 10)
//   Next n lines: m integers each (0 = free cell, 1 = blocked cell)

use std::io::{self, BufRead};

fn movement(step_x: u16, step_y: u16, curr: &mut Vec<char>, grid: &Vec<Vec<u8>>, target_x: u16, target_y: u16) {
    if target_y < step_y ||  target_x < step_x || grid[step_x as usize][step_y as usize] == 1 {
        return;
    }
    if target_x == step_x && target_y == step_y {
        // ans.push(curr.clone());
        curr.iter().for_each(|e| print!("{e}"));
        println!();
        return;
    }
    

    curr.push('R');
    movement(step_x, step_y+1, curr, grid, target_x, target_y);
    curr.pop();   
    curr.push('D');
    movement(step_x+1, step_y, curr, grid, target_x, target_y);
    curr.pop();   
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n m
    let first = lines.next().expect("missing first line").unwrap();
    let mut first = first.split_whitespace();

    let n: usize = first.next().unwrap().parse().unwrap();
    let m: usize = first.next().unwrap().parse().unwrap();

    // Next n lines: the grid (0 = free, 1 = blocked).
    let mut cells: Vec<u8> = Vec::with_capacity(n * m);
    while cells.len() < n * m {
        let line = lines.next().expect("not enough grid cells").unwrap();
        cells.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u8>().unwrap()),
        );
    }

    let grid: Vec<Vec<u8>> = cells.chunks(m).map(|row| row.to_vec()).collect();

    let mut curr: Vec<char> = vec![];
    movement(0, 0, &mut curr, &grid, (n - 1) as u16, (m-1) as u16);

}
