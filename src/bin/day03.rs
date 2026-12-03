use std::collections::HashSet;

fn main() {
    let input = include_str!("../../inputs/day03.txt");

    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    println!("Part 1: {}", count_square_trees(&grid));
    println!("Part 2: {}", count_trees_p2(&grid));
}

fn get_trees(grid: &[Vec<char>]) -> Vec<(i32, i32)> {
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, c)| *c == '#')
                .map(move |(c, _)| (r as i32, c as i32))
        })
        .collect()
}

fn count_square_trees(grid: &[Vec<char>]) -> usize {
    let trees = get_trees(grid);
    let mut count = 0;

    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            if r2 > r1
                && c2 > c1
                && r2 - r1 == c2 - c1
                && grid[r1 as usize][c2 as usize] == '#'
                && grid[r2 as usize][c1 as usize] == '#'
            {
                count += 1;
            }
        }
    }

    count
}

fn count_trees_p2(grid: &[Vec<char>]) -> usize {
    let trees = get_trees(grid);
    let tree_set: HashSet<(i32, i32)> = trees.iter().copied().collect();

    let mut count = 0;

    for &(r, c) in &trees {
        for &(r2, c2) in &trees {
            let dr = r2 - r;
            let dc = c2 - c;

            if dr == 0 && dc == 0 {
                continue;
            }

            let p3 = (r - dc, c + dr);
            let p4 = (r + dr - dc, c + dc + dr);

            if tree_set.contains(&p3) && tree_set.contains(&p4) {
                count += 1;
            }
        }
    }

    count / 4
}
