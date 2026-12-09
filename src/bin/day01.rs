use advent_of_code_2026::read_input;
use std::error::Error;

use std::collections::HashMap;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(1, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.trim().parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut by_count: Vec<(u64, u64)> = counts.into_iter().collect();
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let product: u64 = by_count.iter().take(3).map(|(id, _)| id).product();
    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_the_three_most_common_ids() {
        let input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        assert_eq!(part1(input).unwrap(), "186276");
    }

    #[test]
    fn rejects_a_non_numeric_id() {
        assert!(part1("12\nabc\n").is_err());
    }
}
