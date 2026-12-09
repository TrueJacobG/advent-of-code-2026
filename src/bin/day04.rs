use advent_of_code_2026::read_input;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(4, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let total: usize = input
        .lines()
        .map(|barcode| shortest_instructions(barcode.trim().as_bytes()))
        .sum();
    Ok(total.to_string())
}

fn shortest_instructions(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&length| repeats_every(barcode, length))
        .unwrap_or(barcode.len())
}

fn repeats_every(barcode: &[u8], length: usize) -> bool {
    let mut instructions = vec![b'?'; length];
    for (position, &color) in barcode.iter().enumerate() {
        if color == b'?' {
            continue;
        }
        let slot = &mut instructions[position % length];
        if *slot == b'?' {
            *slot = color;
        } else if *slot != color {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_the_shortest_instruction_lists() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(part1(input).unwrap(), "16");
    }

    #[test]
    fn needs_the_whole_barcode_when_nothing_repeats() {
        assert_eq!(part1("roygbv").unwrap(), "6");
    }
}
