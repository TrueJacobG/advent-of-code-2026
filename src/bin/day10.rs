use advent_of_code_2026::read_input;
use std::collections::VecDeque;
use std::error::Error;

type Cell = (usize, usize);

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(10, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut product: u64 = 1;
    for region in input.split("\n\n").filter(|r| !r.trim().is_empty()) {
        product *= fewest_instructions(region).ok_or("a robot cannot reach a shelter")?;
    }
    Ok(product.to_string())
}

fn fewest_instructions(region: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = region.lines().map(|line| line.as_bytes()).collect();
    let robots = cells_with(&grid, b'@');
    let shelters = cells_with(&grid, b'S');

    let distances: Vec<Vec<Option<u64>>> = robots
        .iter()
        .map(|&robot| {
            let from_robot = distances_from(&grid, robot);
            shelters.iter().map(|&(r, c)| from_robot[r][c]).collect()
        })
        .collect();

    cheapest_assignment(&distances, shelters.len())
}

fn cells_with(grid: &[&[u8]], tile: u8) -> Vec<Cell> {
    let mut cells = Vec::new();
    for (row, line) in grid.iter().enumerate() {
        for (col, &here) in line.iter().enumerate() {
            if here == tile {
                cells.push((row, col));
            }
        }
    }
    cells
}

fn distances_from(grid: &[&[u8]], start: Cell) -> Vec<Vec<Option<u64>>> {
    let mut distances: Vec<Vec<Option<u64>>> =
        grid.iter().map(|line| vec![None; line.len()]).collect();
    distances[start.0][start.1] = Some(0);
    let mut queue = VecDeque::from([start]);

    while let Some((row, col)) = queue.pop_front() {
        let Some(distance) = distances[row][col] else {
            continue;
        };
        let steps = [
            (row.wrapping_sub(1), col),
            (row + 1, col),
            (row, col.wrapping_sub(1)),
            (row, col + 1),
        ];
        for (r, c) in steps {
            let open = grid
                .get(r)
                .and_then(|line| line.get(c))
                .is_some_and(|&t| t != b'#');
            if open && distances[r][c].is_none() {
                distances[r][c] = Some(distance + 1);
                queue.push_back((r, c));
            }
        }
    }
    distances
}

fn cheapest_assignment(distances: &[Vec<Option<u64>>], shelters: usize) -> Option<u64> {
    let mut best: Vec<Option<u64>> = vec![None; 1 << shelters];
    best[0] = Some(0);
    for used in 0..best.len() {
        let Some(cost) = best[used] else { continue };
        let robot = used.count_ones() as usize;
        let Some(robot_distances) = distances.get(robot) else {
            continue;
        };
        for (shelter, distance) in robot_distances.iter().enumerate() {
            let bit = 1 << shelter;
            let Some(distance) = distance else { continue };
            if used & bit != 0 {
                continue;
            }
            let next = used | bit;
            let total = cost + distance;
            if best[next].is_none_or(|current| total < current) {
                best[next] = Some(total);
            }
        }
    }
    best.iter()
        .enumerate()
        .filter(|(used, _)| used.count_ones() as usize == distances.len())
        .filter_map(|(_, cost)| *cost)
        .min()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    const SECOND: &str = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

    const THIRD: &str = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn finds_the_fewest_instructions_per_region() {
        assert_eq!(fewest_instructions(FIRST), Some(28));
        assert_eq!(fewest_instructions(SECOND), Some(36));
        assert_eq!(fewest_instructions(THIRD), Some(48));
    }

    #[test]
    fn multiplies_the_regions_together() {
        let input = format!("{FIRST}\n\n{SECOND}\n\n{THIRD}\n");
        assert_eq!(part1(&input).unwrap(), "48384");
    }

    #[test]
    fn fails_when_a_robot_is_walled_in() {
        assert!(part1("#####\n#@#S#\n#####").is_err());
    }
}
