use std::collections::HashMap;
fn main() {
    let input = include_str!("../../inputs/day02.txt");
    // println!("Part 1: {}", part1(input));
    println!("Part 1: {}", calculate_dist(input));
    println!("Part 2: {}", calculate_dist_part_2(input));
}

fn calculate_dist(input: &str) -> usize {
    let colors = "roygbv";
    let mut current = 0;
    let mut total = 0;

    for c in input.trim().chars() {
        let target = colors.find(c).expect("invalid color");

        let dist = (target + 6 - current) % 6;
        let dist = if dist == 0 { 6 } else { dist };

        total += dist;
        current = target;
    }

    total
}

fn calculate_dist_part_2(input: &str) -> usize {
    let colors = "roygbv";

    let mut freq = [0usize; 6];

    for c in input.trim().chars() {
        let index = colors.find(c).expect("invalid color");
        freq[index] += 1;
    }

    let mut current = 0usize;
    let mut total = 0usize;

    while freq.iter().any(|&count| count > 0) {
        let mut bi = 0;
        let mut bd = 0;

        for i in 0..6 {
            if freq[i] == 0 {
                continue;
            }

            let dist = (i + 6 - current) % 6;
            let dist = if dist == 0 { 6 } else { dist };

            if dist > bd {
                bd = dist;
                bi = i;
            }
        }

        total += bd;
        current = bi;
        freq[bi] -= 1;
    }

    total
}
