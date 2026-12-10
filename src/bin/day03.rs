use advent_of_code_2026::read_input;
use std::collections::HashSet;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(3, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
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

fn part2(map: &str) -> Result<String, Box<dyn Error>> {
    let mut trees = HashSet::new();
    for (row, line) in map.lines().enumerate() {
        for (col, tile) in line.bytes().enumerate() {
            if tile == b'#' {
                trees.insert((row as i64, col as i64));
            }
        }
    }

    let mut directed_edges = 0;
    for &(a_row, a_col) in &trees {
        for &(b_row, b_col) in &trees {
            if (a_row, a_col) == (b_row, b_col) {
                continue;
            }
            let (turned_row, turned_col) = (a_col - b_col, b_row - a_row);
            if trees.contains(&(b_row + turned_row, b_col + turned_col))
                && trees.contains(&(a_row + turned_row, a_col + turned_col))
            {
                directed_edges += 1;
            }
        }
    }
    Ok((directed_edges / 4).to_string())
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

    #[test]
    fn counts_rotated_squares() {
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#").unwrap(), "1");
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#.").unwrap(), "1");
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#..").unwrap(), "1");
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#....").unwrap(),
            "1"
        );
    }

    #[test]
    fn counts_every_size_and_angle() {
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#").unwrap(),
            "6"
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..").unwrap(),
            "6"
        );
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#").unwrap(), "5");
        let full = ["#######"; 7].join("\n");
        assert_eq!(part2(&full).unwrap(), "196");
    }
}
