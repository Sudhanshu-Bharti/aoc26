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
    let answer2 = read_instructions(&barcode);
    println!("Part 2: {}", answer2);
}

fn read_instructions(barcode: &str) -> usize {
    let chars = barcode.as_bytes();
    let n = chars.len();

    for k in 1..=n {
        let mut valid = true;

        for start in 0..k {
            let mut expected = None;

            for i in (start..n).step_by(k) {
                let ch = chars[i];

                if ch == b'?' {
                    continue;
                }

                match expected {
                    Some(existing) if existing != ch => {
                        valid = false;
                        break;
                    }
                    _ => expected = Some(ch),
                }
            }

            if !valid {
                break;
            }
        }

        if valid {
            return k;
        }
    }

    n
}
