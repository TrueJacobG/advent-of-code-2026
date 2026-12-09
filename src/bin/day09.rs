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
}
