// C. Tommy and Dogs
// Contest V starter code:
// https://gist.github.com/DhruvPasricha/2e341a970246b18adf400e0ba3f274f7
//
// Input
//   Line 1: n m
//   Next n lines: m integers each (the grid)

use std::io::{self, BufRead};

fn go_home (x: usize, y: usize, target_x: usize, target_y: usize, curr: &mut Vec<char>, grid: &Vec<Vec<i64>>) {
    if x > target_x || y > target_y || grid[x][y] == 1 {
        return;
    }
    if x == target_x && y == target_y {
        curr.iter().for_each(|e| print!("{e}"));
        println!();
        return;
    }

    curr.push('D');
    go_home(x+1, y, target_x, target_y, curr, grid);
    curr.pop();

    curr.push('R');
    go_home(x, y+1, target_x, target_y, curr, grid);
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

    // Next n lines: the grid.
    let mut cells: Vec<i64> = Vec::with_capacity(n * m);
    while cells.len() < n * m {
        let line = lines.next().expect("not enough grid cells").unwrap();
        cells.extend(
            line.split_whitespace()
                .map(|t| t.parse::<i64>().unwrap()),
        );
    }

    let grid: Vec<Vec<i64>> = cells.chunks(m).map(|row| row.to_vec()).collect();

    let mut curr: Vec<char> = vec![];
    go_home(0, 0, n-1, m-1, &mut curr, &grid);
}
