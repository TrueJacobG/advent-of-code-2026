use advent_of_code_2026::read_input;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(3, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(map: &str) -> Result<String, Box<dyn Error>> {
    let grid: Vec<&[u8]> = map.lines().map(|line| line.as_bytes()).collect();
    let is_tree = |row: usize, col: usize| grid.get(row).and_then(|r| r.get(col)) == Some(&b'#');

    let mut squares = 0;
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if !is_tree(row, col) {
                continue;
            }
            let mut side = 1;
            while row + side < grid.len() && col + side < grid[row].len() {
                if is_tree(row, col + side)
                    && is_tree(row + side, col)
                    && is_tree(row + side, col + side)
                {
                    squares += 1;
                }
                side += 1;
            }
        }
    }
    Ok(squares.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(map: &str) -> String {
        part1(map).unwrap()
    }

    #[test]
    fn finds_a_single_square() {
        assert_eq!(count("#...#\n.....\n.....\n.....\n#...#"), "1");
        assert_eq!(count(".#..#\n.....\n.....\n.#..#\n....."), "1");
        assert_eq!(count(".....\n.....\n.##..\n.##..\n....."), "1");
        assert_eq!(count("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), "1");
    }

    #[test]
    fn finds_nested_and_overlapping_squares() {
        assert_eq!(count("#..#\n.##.\n.##.\n#..#"), "2");
        assert_eq!(count("#...#\n.....\n..#.#\n.....\n#.#.#"), "2");
        assert_eq!(
            count("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            "2"
        );
        assert_eq!(count(".##..\n.##.#\n.....\n#.##.\n..##."), "2");
        assert_eq!(count("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), "5");
    }

    #[test]
    fn counts_every_size_in_a_full_forest() {
        assert_eq!(count("#####\n#####\n#####\n#####\n#####"), "30");
    }
}
