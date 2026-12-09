use advent_of_code_2026::read_input;
use std::error::Error;

const TRACK: &str = "roygbv";

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(2, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(program: &str) -> Result<String, Box<dyn Error>> {
    let mut position = 0;
    let mut total = 0;
    for color in program.trim().chars() {
        let target = TRACK.find(color).ok_or(format!("unknown color {color}"))?;
        let mut distance = (target + TRACK.len() - position) % TRACK.len();
        if distance == 0 {
            distance = TRACK.len();
        }
        total += distance;
        position = target;
    }
    Ok(total.to_string())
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
}
