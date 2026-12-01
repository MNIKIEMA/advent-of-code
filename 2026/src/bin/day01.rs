use std::collections::HashMap;

fn part1(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for &item in input {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut values: Vec<(i64, i64)> = counts.into_iter().collect();
    values.sort_by(|a, b| b.1.cmp(&a.1));
    let mut res: i64 = 1;
    for i in values.iter().take(3) {
        res *= i.0
    }

    res
}

fn part2(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    for &item in input {
        *counts.entry(item).or_insert(0) += 1;
    }
    let mut values: Vec<(i64, i64)> = counts.into_iter().collect();
    values.sort_by(|a, b| a.1.cmp(&b.1));

    let mut res: i64 = 1;
    for i in values.iter().take(3) {
        res *= i.0
    }

    res
}

fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

fn main() {
    let input = aoc_2026::read_input(1);
    let nums = parse(&input);
    println!("Part 1: {}", part1(&nums));
    println!("Part 2: {}", part2(&nums));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
