use advent_of_code_2026::read_input;
use std::error::Error;

const TRACK: &str = "roygbv";

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(2, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(program: &str) -> Result<String, Box<dyn Error>> {
    let mut position = 0;
    let mut total = 0;
    for color in program.trim().chars() {
        let target = track_index(color)?;
        total += distance(position, target);
        position = target;
    }
    Ok(total.to_string())
}

fn part2(program: &str) -> Result<String, Box<dyn Error>> {
    let mut remaining = [0; TRACK.len()];
    for color in program.trim().chars() {
        remaining[track_index(color)?] += 1;
    }

    let mut position = 0;
    let mut total = 0;
    while let Some(target) = (0..TRACK.len())
        .filter(|&color| remaining[color] > 0)
        .max_by_key(|&color| distance(position, color))
    {
        total += distance(position, target);
        remaining[target] -= 1;
        position = target;
    }
    Ok(total.to_string())
}

fn track_index(color: char) -> Result<usize, Box<dyn Error>> {
    TRACK
        .find(color)
        .ok_or(format!("unknown color {color}").into())
}

fn distance(from: usize, to: usize) -> usize {
    let steps = (to + TRACK.len() - from) % TRACK.len();
    if steps == 0 { TRACK.len() } else { steps }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_distances_to_each_next_waypoint() {
        assert_eq!(part1("obbvb").unwrap(), "16");
    }

    #[test]
    fn same_color_means_a_full_lap() {
        assert_eq!(part1("roygbv").unwrap(), "11");
        assert_eq!(part1("vbgyor").unwrap(), "30");
        assert_eq!(part1("vvvvvv").unwrap(), "35");
    }

    #[test]
    fn rejects_an_unknown_color() {
        assert!(part1("rx").is_err());
    }

    #[test]
    fn rearranges_for_the_longest_trip() {
        assert_eq!(part2("rybryb").unwrap(), "32");
        assert_eq!(part2("vrvbvg").unwrap(), "33");
        assert_eq!(part2("groovyyoyo").unwrap(), "55");
        assert_eq!(part2("roygbvroygbvroygbv").unwrap(), "103");
    }
}
