use advent_of_code_2026::read_input;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(8, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let seed = field(input, "Seed")?;
    let start: usize = field(input, "Password start")?.parse()?;
    let length: usize = field(input, "Password length")?.parse()?;
    if start == 0 {
        return Err("password start counts from 1".into());
    }

    let mut letters: Vec<char> = seed.chars().collect();
    let end = start - 1 + length;
    let mut step = 1;
    while letters.len() < end {
        let first = step - 1;
        let chunk: Vec<char> = letters[first..first + step].iter().rev().copied().collect();
        letters.extend(chunk);
        step += 1;
    }

    Ok(letters[start - 1..end].iter().collect())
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
}
