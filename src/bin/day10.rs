use advent_of_code_2026::read_input;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::error::Error;

type Cell = (usize, usize);

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(10, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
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

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    let mut product: u64 = 1;
    for region in input.split("\n\n").filter(|r| !r.trim().is_empty()) {
        product *= fewest_broadcasts(region).ok_or("the robots can never all shelter")?;
    }
    Ok(product.to_string())
}

struct Maze {
    moves: Vec<[u16; 4]>,
    shelter: Vec<bool>,
}

fn fewest_broadcasts(region: &str) -> Option<u64> {
    let grid: Vec<&[u8]> = region.lines().map(|line| line.as_bytes()).collect();
    let mazes: Vec<Maze> = cells_with(&grid, b'@')
        .into_iter()
        .map(|robot| explore(&grid, robot))
        .collect();
    let sizes: Vec<usize> = mazes.iter().map(|maze| maze.moves.len()).collect();

    let groups: Vec<Vec<usize>> = if mazes.len() < 2 {
        vec![(0..mazes.len()).collect()]
    } else {
        (0..mazes.len())
            .flat_map(|a| (a + 1..mazes.len()).map(move |b| vec![a, b]))
            .collect()
    };
    let group_tables: Vec<Vec<Option<u32>>> = groups
        .iter()
        .map(|group| {
            let members: Vec<&Maze> = group.iter().map(|&robot| &mazes[robot]).collect();
            distances_to_shelter(&members)
        })
        .collect();
    let estimate = |robots: &[u16]| -> Option<u32> {
        let mut most = 0;
        for (group, table) in groups.iter().zip(&group_tables) {
            let members: Vec<u16> = group.iter().map(|&robot| robots[robot]).collect();
            let member_sizes: Vec<usize> = group.iter().map(|&robot| sizes[robot]).collect();
            most = most.max(table[encode(&members, &member_sizes)]?);
        }
        Some(most)
    };

    let start = vec![0; mazes.len()];
    let mut best: HashMap<u128, u32> = HashMap::from([(encode_all(&start, &sizes), 0)]);
    let mut queue = BinaryHeap::from([Reverse((estimate(&start)?, 0, start))]);
    while let Some(Reverse((_, instructions, robots))) = queue.pop() {
        if best
            .get(&encode_all(&robots, &sizes))
            .is_some_and(|&known| known < instructions)
        {
            continue;
        }
        if robots
            .iter()
            .zip(&mazes)
            .all(|(&at, maze)| maze.shelter[at as usize])
        {
            return Some(u64::from(instructions));
        }
        for direction in 0..4 {
            let next: Vec<u16> = robots
                .iter()
                .zip(&mazes)
                .map(|(&at, maze)| maze.moves[at as usize][direction])
                .collect();
            let cost = instructions + 1;
            let key = encode_all(&next, &sizes);
            if best.get(&key).is_some_and(|&known| known <= cost) {
                continue;
            }
            let Some(remaining) = estimate(&next) else {
                continue;
            };
            best.insert(key, cost);
            queue.push(Reverse((cost + remaining, cost, next)));
        }
    }
    None
}

fn distances_to_shelter(mazes: &[&Maze]) -> Vec<Option<u32>> {
    let sizes: Vec<usize> = mazes.iter().map(|maze| maze.moves.len()).collect();
    let states: usize = sizes.iter().product();
    let move_all = |state: usize, direction: usize| {
        let robots = decode(state, &sizes);
        let moved: Vec<u16> = robots
            .iter()
            .zip(mazes)
            .map(|(&at, maze)| maze.moves[at as usize][direction])
            .collect();
        encode(&moved, &sizes)
    };

    let mut first_from = vec![0; states + 1];
    for state in 0..states {
        for direction in 0..4 {
            first_from[move_all(state, direction) + 1] += 1;
        }
    }
    for state in 0..states {
        first_from[state + 1] += first_from[state];
    }
    let mut came_from = vec![0; states * 4];
    let mut filled = first_from.clone();
    for state in 0..states {
        for direction in 0..4 {
            let target = move_all(state, direction);
            came_from[filled[target]] = state;
            filled[target] += 1;
        }
    }

    let mut distances = vec![None; states];
    let mut queue = VecDeque::new();
    for (state, distance) in distances.iter_mut().enumerate() {
        let robots = decode(state, &sizes);
        if robots
            .iter()
            .zip(mazes)
            .all(|(&at, maze)| maze.shelter[at as usize])
        {
            *distance = Some(0);
            queue.push_back(state);
        }
    }
    while let Some(state) = queue.pop_front() {
        let Some(distance) = distances[state] else {
            continue;
        };
        for &previous in &came_from[first_from[state]..first_from[state + 1]] {
            if distances[previous].is_none() {
                distances[previous] = Some(distance + 1);
                queue.push_back(previous);
            }
        }
    }
    distances
}

fn encode(robots: &[u16], sizes: &[usize]) -> usize {
    robots
        .iter()
        .zip(sizes)
        .fold(0, |state, (&at, &size)| state * size + at as usize)
}

fn encode_all(robots: &[u16], sizes: &[usize]) -> u128 {
    robots.iter().zip(sizes).fold(0, |state, (&at, &size)| {
        state * size as u128 + u128::from(at)
    })
}

fn decode(state: usize, sizes: &[usize]) -> Vec<u16> {
    let mut rest = state;
    let mut robots = vec![0; sizes.len()];
    for (slot, &size) in robots.iter_mut().zip(sizes).rev() {
        *slot = (rest % size) as u16;
        rest /= size;
    }
    robots
}

fn explore(grid: &[&[u8]], start: Cell) -> Maze {
    let open = |(row, col): Cell| {
        grid.get(row)
            .and_then(|line| line.get(col))
            .is_some_and(|&t| t != b'#')
    };
    let steps = |(row, col): Cell| {
        [
            (row.wrapping_sub(1), col),
            (row + 1, col),
            (row, col.wrapping_sub(1)),
            (row, col + 1),
        ]
    };

    let mut ids: HashMap<Cell, u16> = HashMap::from([(start, 0)]);
    let mut cells = vec![start];
    let mut next_to_visit = 0;
    while let Some(&cell) = cells.get(next_to_visit) {
        next_to_visit += 1;
        for step in steps(cell) {
            if open(step) && !ids.contains_key(&step) {
                ids.insert(step, cells.len() as u16);
                cells.push(step);
            }
        }
    }

    let moves = cells
        .iter()
        .map(|&cell| steps(cell).map(|step| ids.get(&step).copied().unwrap_or(ids[&cell])))
        .collect();
    let shelter = cells
        .iter()
        .map(|&(row, col)| grid[row][col] == b'S')
        .collect();
    Maze { moves, shelter }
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

    #[test]
    fn broadcasts_the_fewest_instructions_per_region() {
        assert_eq!(fewest_broadcasts(FIRST), Some(21));
        assert_eq!(fewest_broadcasts(SECOND), Some(16));
        assert_eq!(fewest_broadcasts(THIRD), Some(34));
    }

    #[test]
    fn multiplies_the_broadcast_counts() {
        let input = format!("{FIRST}\n\n{SECOND}\n\n{THIRD}\n");
        assert_eq!(part2(&input).unwrap(), (21 * 16 * 34).to_string());
    }
}
