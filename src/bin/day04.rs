fn main() {
    let input = include_str!("../../inputs/day04.txt");
    let answer: usize = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(read_instructions)
        .sum();
    println!("Part 1: {}", answer);

    let barcode: String = input.lines().collect();
    // println!("Barcode length: {}", barcode.len());
    let answer2 = read_instructions_part2(&barcode);
    println!("Part 2: {}", answer2);
}

fn read_instructions_part2(barcode: &str) -> usize {
    // utf 8 ascii
    let chars = barcode.as_bytes();
    let n = chars.len();

    for k in 1..=n {
        let mut pattern = vec![b'?'; k];
        let mut valid = true;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == b'?' {
                continue;
            }

            let pos = i % k;

            if pattern[pos] != b'?' && pattern[pos] != ch {
                valid = false;
                break;
            }

            pattern[pos] = ch;
        }

        if valid {
            return k;
        }
    }

    n
}

fn read_instructions(barcode: &str) -> usize {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();

    for k in 1..=n {
        let mut pattern: Vec<Option<char>> = vec![None; k];
        let mut valid = true;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }

            let pos = i % k;

            match pattern[pos] {
                Some(existing) if existing != ch => {
                    valid = false;
                    break;
                }
                _ => pattern[pos] = Some(ch),
            }
        }

        if valid {
            return k;
        }
    }

    n
}
