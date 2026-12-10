use advent_of_code_2026::read_input;
use std::collections::HashMap;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(1, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut by_count = count_ids(input)?;
    by_count.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(product_of_first_three(&by_count))
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    let mut by_count = count_ids(input)?;
    by_count.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    Ok(product_of_first_three(&by_count))
}

fn count_ids(input: &str) -> Result<Vec<(u64, u64)>, Box<dyn Error>> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for line in input.lines() {
        let id: u64 = line.trim().parse()?;
        *counts.entry(id).or_insert(0) += 1;
    }
    Ok(counts.into_iter().collect())
}

fn product_of_first_three(ids_with_counts: &[(u64, u64)]) -> String {
    let product: u64 = ids_with_counts.iter().take(3).map(|(id, _)| id).product();
    product.to_string()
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

    #[test]
    fn multiplies_the_three_least_common_ids() {
        let input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        assert_eq!(part2(input).unwrap(), "193050");
    }
}
