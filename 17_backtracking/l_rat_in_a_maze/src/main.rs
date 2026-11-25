// L. Rat in a Maze
// https://codeforces.com/group/DNruwPkRNA/contest/733753/problem/L
//
// Input
//   Line 1: n (2 <= n <= 5)
//   Next n lines: n integers each (0 = blocked cell, 1 = free cell)
//
// Output
//   Line 1: number of valid paths
//   Then one path per line as a string of U/D/L/R moves,
//   in lexicographically smallest order.
//   If no path exists, print 0.

use std::io::{self, BufRead};

fn movement(step_x: usize, step_y: usize, curr: &mut Vec<char>, grid: &Vec<Vec<u8>>, target_x: usize, target_y: usize , visited: &mut Vec<Vec<bool>>, ans: &mut Vec<String>) {
    if target_y < step_y ||  target_x < step_x || visited[step_x][step_y ] || grid[step_x][step_y] == 0 {
        return;
    }
    if target_x == step_x && target_y == step_y {
        ans.push(curr.iter().collect());
        // curr.iter().for_each(|e| print!("{e}"));
        // println!();
        return;
    }
    
    visited[step_x][step_y] = true;
    curr.push('D');
    movement(step_x+1, step_y, curr, grid, target_x, target_y, visited, ans);
    curr.pop(); 

    if step_y > 0 {
        curr.push('L');
        movement(step_x, step_y-1, curr, grid, target_x, target_y, visited, ans);
        curr.pop();  
    }
    
    curr.push('R');
    movement(step_x, step_y+1, curr, grid, target_x, target_y, visited, ans);
    curr.pop();   

    if step_x > 0{
        curr.push('U');
        movement(step_x-1, step_y, curr, grid, target_x, target_y, visited, ans);
        curr.pop();  
    }

    visited[step_x][step_y] = false;
}

#[allow(unused_variables, unused_mut)]
fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // Line 1: n
    let first = lines.next().expect("missing first line").unwrap();
    let n: usize = first.trim().parse().unwrap();

    // Next n lines: the maze (0 = blocked, 1 = free).
    let mut cells: Vec<u8> = Vec::with_capacity(n * n);
    while cells.len() < n * n {
        let line = lines.next().expect("not enough maze cells").unwrap();
        cells.extend(
            line.split_whitespace()
                .map(|t| t.parse::<u8>().unwrap()),
        );
    }
    let maze: Vec<Vec<u8>> = cells.chunks(n).map(|row| row.to_vec()).collect();

    let mut visited: Vec<Vec<bool>> = vec![vec![false; n]; n];
    let mut curr: Vec<char> = vec![];
    let mut ans: Vec<String> = vec![];

    movement(0, 0, &mut curr, &maze, n-1, n-1, &mut visited, &mut ans);
    println!("{}", ans.len());
    ans.iter().for_each(|path| println!("{path}"));
}
