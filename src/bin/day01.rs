use std::collections::HashMap;
fn main() {
    let input = include_str!("../../inputs/day01.txt");
    // println!("Part 1: {}", part1(input));
    println!("Part 1: {:?}", frequency(input, false));
    println!("Part 2: {:?}", frequency(input, true));
    // println!("Part 2: {}", part2(input));
}

fn frequency(input: &str, asc: bool) -> Vec<(usize, usize)> {
    let mut map: HashMap<usize, usize> = HashMap::new();
    for line in input.lines().filter(|l| !l.is_empty()) {
        let num: usize = line.trim().parse().expect("invalid number");
        *map.entry(num).or_default() += 1;
    }
    let mut vec: Vec<_> = map.into_iter().collect();
    if asc {
        vec.sort_by(|a, b| a.1.cmp(&b.1));
    } else {
        vec.sort_by(|a, b| b.1.cmp(&a.1));
    }
    vec.truncate(3);
    vec
}

fn part1(input: &str) -> usize {
    input.lines().filter(|line| !line.is_empty()).count()
}

fn part2(_input: &str) -> usize {
    0
}
