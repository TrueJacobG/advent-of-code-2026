use advent_of_code_2026::read_input;
use std::error::Error;

const ITEM: i64 = 2026;
type Range = (i64, i64);

enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

enum Condition {
    Always,
    Below(i64),
    Above(i64),
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(11, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut acc = ITEM;
    for (operation, condition) in parse_program(input)? {
        let runs = match condition {
            Condition::Always => true,
            Condition::Below(limit) => acc < limit,
            Condition::Above(limit) => acc > limit,
        };
        if runs {
            acc = match operation {
                Operation::Add(x) => acc + x,
                Operation::SubtractFrom(x) => x - acc,
            };
        }
    }
    Ok(acc.to_string())
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    let mut targets: Vec<Range> = vec![(ITEM, ITEM)];
    for (operation, condition) in parse_program(input)?.iter().rev() {
        let (runs_when, skips_when) = match condition {
            Condition::Always => ((i64::MIN, i64::MAX), None),
            Condition::Below(limit) => ((i64::MIN, limit - 1), Some((*limit, i64::MAX))),
            Condition::Above(limit) => ((limit + 1, i64::MAX), Some((i64::MIN, *limit))),
        };
        let mut before = Vec::new();
        for &target in &targets {
            before.extend(overlap(undo(operation, target), runs_when));
            if let Some(skips_when) = skips_when {
                before.extend(overlap(target, skips_when));
            }
        }
        targets = merge(before);
    }

    let count: i64 = targets.iter().map(|(low, high)| high - low + 1).sum();
    Ok(count.to_string())
}

fn undo(operation: &Operation, (low, high): Range) -> Range {
    match operation {
        Operation::Add(x) => (low - x, high - x),
        Operation::SubtractFrom(x) => (x - high, x - low),
    }
}

fn overlap(a: Range, b: Range) -> Option<Range> {
    let low = a.0.max(b.0);
    let high = a.1.min(b.1);
    (low <= high).then_some((low, high))
}

fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_unstable();
    let mut merged: Vec<Range> = Vec::new();
    for (low, high) in ranges {
        match merged.last_mut() {
            Some(last) if low <= last.1 + 1 => last.1 = last.1.max(high),
            _ => merged.push((low, high)),
        }
    }
    merged
}

fn parse_program(input: &str) -> Result<Vec<(Operation, Condition)>, Box<dyn Error>> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> Result<(Operation, Condition), Box<dyn Error>> {
    let (instruction, condition) = match line.split_once(" if acc ") {
        Some((instruction, condition)) => (instruction, parse_condition(condition)?),
        None => (line, Condition::Always),
    };
    let body = instruction
        .trim()
        .strip_prefix("acc = ")
        .ok_or(format!("bad instruction {line}"))?;

    let operation = if let Some(x) = body.strip_prefix("acc + ") {
        Operation::Add(x.parse()?)
    } else if let Some(x) = body.strip_suffix(" - acc") {
        Operation::SubtractFrom(x.parse()?)
    } else {
        return Err(format!("bad instruction {line}").into());
    };
    Ok((operation, condition))
}

fn parse_condition(text: &str) -> Result<Condition, Box<dyn Error>> {
    if let Some(limit) = text.strip_prefix("< ") {
        return Ok(Condition::Below(limit.trim().parse()?));
    }
    if let Some(limit) = text.strip_prefix("> ") {
        return Ok(Condition::Above(limit.trim().parse()?));
    }
    Err(format!("bad condition {text}").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn locates_item_2026() {
        assert_eq!(part1(EXAMPLE).unwrap(), "3545");
    }

    #[test]
    fn skips_an_instruction_when_its_condition_fails() {
        assert_eq!(part1("acc = acc + 10 if acc > 5000").unwrap(), "2026");
        assert_eq!(part1("acc = 0 - acc if acc < 3000").unwrap(), "-2026");
    }

    #[test]
    fn rejects_an_unknown_instruction() {
        assert!(part1("acc = acc * 2").is_err());
    }

    #[test]
    fn counts_every_location_that_produces_item_2026() {
        assert_eq!(part2(EXAMPLE).unwrap(), "40");
    }

    #[test]
    fn counts_both_sides_of_a_mirror() {
        let program = "acc = 0 - acc if acc < 0\nacc = acc + 2016";
        assert_eq!(part2(program).unwrap(), "2");
    }

    #[test]
    fn finds_nothing_when_2026_is_out_of_reach() {
        assert_eq!(
            part2("acc = 0 - acc if acc < 0\nacc = acc + 3000").unwrap(),
            "0"
        );
    }
}
