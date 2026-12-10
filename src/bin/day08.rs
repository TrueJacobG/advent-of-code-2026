use advent_of_code_2026::read_input;
use std::error::Error;

const PART2_SHIFT: u64 = 100_000_000_000_000;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(8, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    password(input, 0)
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    password(input, PART2_SHIFT)
}

fn password(input: &str, shift: u64) -> Result<String, Box<dyn Error>> {
    let seed: Vec<char> = field(input, "Seed")?.chars().collect();
    let start = field(input, "Password start")?.parse::<u64>()? + shift;
    let length: u64 = field(input, "Password length")?.parse()?;
    if seed.is_empty() || start == 0 {
        return Err("need a seed and a password start from 1".into());
    }

    let first = start - 1;
    Ok((first..first + length)
        .map(|position| letter_at(&seed, position))
        .collect())
}

fn letter_at(seed: &[char], position: u64) -> char {
    let seed_length = seed.len() as u64;
    let mut position = position;
    while position >= seed_length {
        let step = step_containing(seed_length, position);
        let offset = position - length_before(seed_length, step);
        position = 2 * step - 2 - offset;
    }
    seed[position as usize]
}

fn length_before(seed_length: u64, step: u64) -> u64 {
    seed_length + (step - 1) * step / 2
}

fn step_containing(seed_length: u64, position: u64) -> u64 {
    let mut step = ((2 * (position - seed_length)) as f64).sqrt() as u64;
    step = step.max(1);
    while length_before(seed_length, step + 1) <= position {
        step += 1;
    }
    while step > 1 && length_before(seed_length, step) > position {
        step -= 1;
    }
    step
}

fn field<'a>(input: &'a str, name: &str) -> Result<&'a str, Box<dyn Error>> {
    input
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
        .map(str::trim)
        .ok_or(format!("missing {name}").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_password_from_the_grown_string() {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";
        assert_eq!(part1(input).unwrap(), "dceacbed");
    }

    #[test]
    fn grows_by_appending_reversed_chunks() {
        let input = "Seed: abcde\nPassword start: 1\nPassword length: 11\n";
        assert_eq!(part1(input).unwrap(), "abcdeacbedc");
    }

    #[test]
    fn rejects_a_missing_field() {
        assert!(part1("Seed: abcde\n").is_err());
    }

    #[test]
    fn reads_the_password_far_out_without_building_the_string() {
        let input = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";
        assert_eq!(part2(input).unwrap(), "edebcaac");
    }
}
