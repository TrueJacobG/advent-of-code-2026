use advent_of_code_2026::read_input;
use std::error::Error;

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;

const SHAPES: [(char, u8, u64); 6] = [
    ('|', UP | DOWN, 2),
    ('-', LEFT | RIGHT, 3),
    ('F', DOWN | RIGHT, 5),
    ('7', DOWN | LEFT, 7),
    ('L', UP | RIGHT, 11),
    ('J', UP | LEFT, 13),
];
const ANY_SHAPE: u8 = 0b11_1111;

const DIRECTIONS: [(u8, u8, isize, isize); 4] = [
    (UP, DOWN, -1, 0),
    (RIGHT, LEFT, 0, 1),
    (DOWN, UP, 1, 0),
    (LEFT, RIGHT, 0, -1),
];

type Board = Vec<Vec<Option<u8>>>;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(9, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut board = parse_board(input)?;
    deduce(&mut board);
    Ok(print_time(&board).to_string())
}

fn parse_board(input: &str) -> Result<Board, Box<dyn Error>> {
    input
        .lines()
        .map(|line| line.chars().map(parse_tile).collect())
        .collect()
}

fn parse_tile(tile: char) -> Result<Option<u8>, Box<dyn Error>> {
    match tile {
        '#' => Ok(None),
        '.' => Ok(Some(ANY_SHAPE)),
        _ => SHAPES
            .iter()
            .position(|&(symbol, _, _)| symbol == tile)
            .map(|index| Some(1 << index))
            .ok_or(format!("unknown tile {tile}").into()),
    }
}

fn shapes_connecting(shapes: u8, direction: u8) -> u8 {
    let mut result = 0;
    for (index, &(_, connections, _)) in SHAPES.iter().enumerate() {
        let bit = 1 << index;
        if shapes & bit != 0 && connections & direction != 0 {
            result |= bit;
        }
    }
    result
}

fn neighbor(board: &Board, row: usize, col: usize, dr: isize, dc: isize) -> Option<u8> {
    let r = row.checked_add_signed(dr)?;
    let c = col.checked_add_signed(dc)?;
    *board.get(r)?.get(c)?
}

fn deduce(board: &mut Board) {
    let mut changed = true;
    while changed {
        changed = false;
        for row in 0..board.len() {
            for col in 0..board[row].len() {
                let Some(shapes) = board[row][col] else {
                    continue;
                };
                if shapes.count_ones() <= 1 {
                    continue;
                }
                let mut remaining = shapes;
                for &(direction, opposite, dr, dc) in &DIRECTIONS {
                    let next = neighbor(board, row, col, dr, dc).unwrap_or(0);
                    let next_connecting_back = shapes_connecting(next, opposite);
                    if next_connecting_back == 0 {
                        remaining &= !shapes_connecting(ANY_SHAPE, direction);
                    } else if next_connecting_back == next {
                        remaining &= shapes_connecting(ANY_SHAPE, direction);
                    }
                }
                if remaining != shapes {
                    board[row][col] = Some(remaining);
                    changed = true;
                }
            }
        }
    }
}

fn print_time(board: &Board) -> u64 {
    let mut total = 0;
    for (row, tiles) in board.iter().enumerate() {
        for (col, tile) in tiles.iter().enumerate() {
            let Some(shapes) = tile else { continue };
            if shapes.count_ones() != 1 {
                continue;
            }
            let (_, _, base) = SHAPES[shapes.trailing_zeros() as usize];
            total += base * (1 + row as u64 + 1000 * col as u64);
        }
    }
    total
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    let circuit = Circuit::parse(input)?
        .solve()
        .ok_or("the traces cannot form a single loop")?;
    Ok(circuit.print_time().to_string())
}

#[derive(Clone, Copy, PartialEq)]
enum Wire {
    Unknown,
    On,
    Off,
}

struct Contradiction;

#[derive(Clone)]
struct Circuit {
    width: usize,
    height: usize,
    open: Vec<bool>,
    wires: Vec<Wire>,
    path_end: Vec<usize>,
    wires_on: usize,
    open_tiles: usize,
}

impl Circuit {
    fn parse(input: &str) -> Result<Circuit, Box<dyn Error>> {
        let board = parse_board(input)?;
        let height = board.len();
        let width = board.first().map_or(0, Vec::len);
        if board.iter().any(|row| row.len() != width) {
            return Err("rows have different lengths".into());
        }

        let open: Vec<bool> = board.iter().flatten().map(Option::is_some).collect();
        let mut circuit = Circuit {
            width,
            height,
            open_tiles: open.iter().filter(|&&o| o).count(),
            open,
            wires: vec![Wire::Unknown; 2 * width * height],
            path_end: (0..width * height).collect(),
            wires_on: 0,
        };

        let invalid = || "the board contradicts itself";
        for (tile, shapes) in board.iter().flatten().enumerate() {
            let Some(shapes) = *shapes else { continue };
            for &(direction, _, _, _) in &DIRECTIONS {
                let leads_somewhere = circuit
                    .neighbor(tile, direction)
                    .is_some_and(|n| circuit.open[n]);
                if !leads_somewhere {
                    circuit.set_off(tile, direction).map_err(|_| invalid())?;
                } else if shapes.count_ones() == 1 {
                    if shapes_connecting(shapes, direction) != 0 {
                        circuit.set_on(tile, direction).map_err(|_| invalid())?;
                    } else {
                        circuit.set_off(tile, direction).map_err(|_| invalid())?;
                    }
                }
            }
        }
        Ok(circuit)
    }

    fn solve(mut self) -> Option<Circuit> {
        loop {
            self.propagate().ok()?;
            if self.wires_on == self.open_tiles {
                return Some(self);
            }
            let (tile, direction) = self.pick_guess()?;
            let mut guess = self.clone();
            if guess.set_on(tile, direction).is_ok()
                && let Some(solved) = guess.solve()
            {
                return Some(solved);
            }
            self.set_off(tile, direction).ok()?;
        }
    }

    fn propagate(&mut self) -> Result<(), Contradiction> {
        let mut changed = true;
        while changed {
            changed = false;
            for tile in 0..self.open.len() {
                if !self.open[tile] {
                    continue;
                }
                let on = self.count(tile, Wire::On);
                let unknown = self.unknown_directions(tile);
                if unknown.is_empty() {
                    if on != 2 {
                        return Err(Contradiction);
                    }
                    continue;
                }
                if on + unknown.len() < 2 {
                    return Err(Contradiction);
                }
                if on == 2 {
                    for direction in unknown {
                        self.set_off(tile, direction)?;
                    }
                    changed = true;
                } else if on + unknown.len() == 2 {
                    for direction in unknown {
                        self.set_on(tile, direction)?;
                    }
                    changed = true;
                } else if on == 1 {
                    for direction in unknown {
                        if self.closes_loop_too_early(tile, direction) {
                            self.set_off(tile, direction)?;
                            changed = true;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn pick_guess(&self) -> Option<(usize, u8)> {
        let open_tiles = (0..self.open.len()).filter(|&tile| self.open[tile]);
        let mut fallback = None;
        for tile in open_tiles {
            let Some(&direction) = self.unknown_directions(tile).first() else {
                continue;
            };
            if self.count(tile, Wire::On) == 1 {
                return Some((tile, direction));
            }
            fallback = fallback.or(Some((tile, direction)));
        }
        fallback
    }

    fn closes_loop_too_early(&self, tile: usize, direction: u8) -> bool {
        let Some(next) = self.neighbor(tile, direction) else {
            return false;
        };
        self.path_end[tile] == next && self.wires_on + 1 != self.open_tiles
    }

    fn set_on(&mut self, tile: usize, direction: u8) -> Result<(), Contradiction> {
        let (Some(wire), Some(next)) = (self.wire(tile, direction), self.neighbor(tile, direction))
        else {
            return Err(Contradiction);
        };
        match self.wires[wire] {
            Wire::On => return Ok(()),
            Wire::Off => return Err(Contradiction),
            Wire::Unknown => {}
        }
        if self.count(tile, Wire::On) >= 2 || self.count(next, Wire::On) >= 2 {
            return Err(Contradiction);
        }
        if self.closes_loop_too_early(tile, direction) {
            return Err(Contradiction);
        }
        let (tile_end, next_end) = (self.path_end[tile], self.path_end[next]);
        self.path_end[tile_end] = next_end;
        self.path_end[next_end] = tile_end;
        self.wires[wire] = Wire::On;
        self.wires_on += 1;
        Ok(())
    }

    fn set_off(&mut self, tile: usize, direction: u8) -> Result<(), Contradiction> {
        let Some(wire) = self.wire(tile, direction) else {
            return Ok(());
        };
        match self.wires[wire] {
            Wire::On => Err(Contradiction),
            _ => {
                self.wires[wire] = Wire::Off;
                Ok(())
            }
        }
    }

    fn neighbor(&self, tile: usize, direction: u8) -> Option<usize> {
        let (row, col) = (tile / self.width, tile % self.width);
        let (row, col) = match direction {
            UP => (row.checked_sub(1)?, col),
            DOWN => (row + 1, col),
            LEFT => (row, col.checked_sub(1)?),
            _ => (row, col + 1),
        };
        (row < self.height && col < self.width).then_some(row * self.width + col)
    }

    fn wire(&self, tile: usize, direction: u8) -> Option<usize> {
        let next = self.neighbor(tile, direction)?;
        let vertical_wires = self.width * self.height;
        Some(match direction {
            UP => next,
            DOWN => tile,
            LEFT => vertical_wires + next,
            _ => vertical_wires + tile,
        })
    }

    fn state(&self, tile: usize, direction: u8) -> Wire {
        self.wire(tile, direction)
            .map_or(Wire::Off, |wire| self.wires[wire])
    }

    fn count(&self, tile: usize, state: Wire) -> usize {
        DIRECTIONS
            .iter()
            .filter(|&&(direction, _, _, _)| self.state(tile, direction) == state)
            .count()
    }

    fn unknown_directions(&self, tile: usize) -> Vec<u8> {
        DIRECTIONS
            .iter()
            .map(|&(direction, _, _, _)| direction)
            .filter(|&direction| self.state(tile, direction) == Wire::Unknown)
            .collect()
    }

    fn print_time(&self) -> u64 {
        let mut total = 0;
        for tile in (0..self.open.len()).filter(|&tile| self.open[tile]) {
            let connections = DIRECTIONS
                .iter()
                .map(|&(direction, _, _, _)| direction)
                .filter(|&direction| self.state(tile, direction) == Wire::On)
                .fold(0, |mask, direction| mask | direction);
            let Some(&(_, _, base)) = SHAPES.iter().find(|&&(_, c, _)| c == connections) else {
                continue;
            };
            let (row, col) = (tile / self.width, tile % self.width);
            total += base * (1 + row as u64 + 1000 * col as u64);
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_an_intact_board() {
        assert_eq!(part1("F-7\n|#|\nL-J").unwrap(), "50104");
    }

    #[test]
    fn deduces_forced_traces_before_timing() {
        let board = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
        assert_eq!(part1(board).unwrap(), "290521");
    }

    #[test]
    fn keeps_deducing_until_nothing_changes() {
        let board = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(part1(board).unwrap(), "1853455");
    }

    #[test]
    fn rejects_an_unknown_tile() {
        assert!(part1("F-x").is_err());
    }

    #[test]
    fn closes_the_first_board_into_one_loop() {
        let board = "...#..\n......\nF...F.\nL..7..\n......\n...#..";
        assert_eq!(part2(board).unwrap(), "662985");
    }

    #[test]
    fn closes_the_larger_board_into_one_loop() {
        let board = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(part2(board).unwrap(), "2663193");
    }

    #[test]
    fn fails_when_no_single_loop_exists() {
        assert!(part2("...\n.#.").is_err());
    }
}
