use utils::parse_lines;

const INPUT: &str = include_str!("../../inputs/day01.txt");

///
/// Answer =
///
fn part1(input: &str) -> i32 {
    let lines = parse_lines(input);
    0
}

///
/// Answer =
///
fn part2(input: &str) -> u64 {
    let lines = parse_lines(input);
    0
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
