use advent_of_code_2026::read_input;
use std::error::Error;

use std::collections::HashSet;

const MAX_PRESSES: usize = 3;
const MAX_SCREEN_VALUE: u64 = 9999;

enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Octal,
    Backspace,
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(5, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let buttons = parse_buttons(input)?;

    Ok(reachable_sum(&buttons, MAX_PRESSES, u64::MAX).to_string())
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    let buttons = parse_buttons(input)?;
    Ok(reachable_sum(&buttons, usize::MAX, MAX_SCREEN_VALUE).to_string())
}

fn parse_buttons(input: &str) -> Result<Vec<Button>, Box<dyn Error>> {
    input.split_whitespace().map(parse_button).collect()
}

fn reachable_sum(buttons: &[Button], max_presses: usize, max_value: u64) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    let mut presses = 0;
    while !frontier.is_empty() && presses < max_presses {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let result = press(value, button);
                if result <= max_value && seen.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
        presses += 1;
    }
    seen.iter().sum()
}

fn parse_button(token: &str) -> Result<Button, Box<dyn Error>> {
    let label = token
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or(format!("bad button {token}"))?;

    if label == "oct" {
        return Ok(Button::Octal);
    }
    if label == "bksp" {
        return Ok(Button::Backspace);
    }
    if let Some(n) = label.strip_prefix('*') {
        return Ok(Button::Multiply(n.parse()?));
    }
    if let Some(n) = label.strip_prefix('/') {
        return Ok(Button::Divide(n.parse()?));
    }
    if let Some((from, to)) = label.split_once("->") {
        return Ok(Button::Replace(single_digit(from)?, single_digit(to)?));
    }
    Ok(Button::Append(label.parse()?))
}

fn single_digit(text: &str) -> Result<char, Box<dyn Error>> {
    match text.as_bytes() {
        [digit] if digit.is_ascii_digit() => Ok(*digit as char),
        _ => Err(format!("not a single digit: {text}").into()),
    }
}

fn press(value: u64, button: &Button) -> u64 {
    match button {
        Button::Append(n) if value == 0 => *n,
        Button::Append(n) => digits_to_number(&format!("{value}{n}")),
        Button::Multiply(n) => value * n,
        Button::Divide(n) => value / n,
        Button::Replace(from, to) => {
            let replaced: String = value
                .to_string()
                .chars()
                .map(|c| if c == *from { *to } else { c })
                .collect();
            digits_to_number(&replaced)
        }
        Button::Octal => digits_to_number(&format!("{value:o}")),
        Button::Backspace => value / 10,
    }
}

fn digits_to_number(digits: &str) -> u64 {
    digits
        .bytes()
        .fold(0, |number, digit| number * 10 + u64::from(digit - b'0'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_every_value_reachable_in_three_presses() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(), "4268");
    }

    #[test]
    fn single_buttons_follow_the_display_rules() {
        assert_eq!(press(0, &Button::Multiply(11)), 0);
        assert_eq!(press(123, &Button::Multiply(11)), 1353);
        assert_eq!(press(118, &Button::Divide(7)), 16);
        assert_eq!(press(101, &Button::Replace('1', '8')), 808);
        assert_eq!(press(0, &Button::Replace('0', '8')), 8);
        assert_eq!(press(123, &Button::Octal), 173);
        assert_eq!(press(173, &Button::Octal), 255);
        assert_eq!(press(26, &Button::Backspace), 2);
        assert_eq!(press(2, &Button::Backspace), 0);
        assert_eq!(press(0, &Button::Append(7)), 7);
        assert_eq!(press(12, &Button::Append(34)), 1234);
    }

    #[test]
    fn rejects_an_unknown_button() {
        assert!(part1("[9] [sqrt]").is_err());
    }

    #[test]
    fn sums_everything_reachable_on_a_four_digit_screen() {
        assert_eq!(
            part2("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap(),
            "35332647"
        );
    }
}
