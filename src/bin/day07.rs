use advent_of_code_2026::read_input;
use std::error::Error;

use std::collections::HashMap;

type Point = (f64, f64);

enum Place {
    At(Point),
    Offset(Point, String),
    Between(String, String),
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(7, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let mut places = HashMap::new();
    for line in input.lines() {
        let (name, place) = parse_line(line)?;
        places.insert(name, place);
    }
    let (x, y) = locate("SHOVEL", &places, &mut HashMap::new())?;
    Ok(format!("{x},{y}"))
}

fn parse_line(line: &str) -> Result<(String, Place), Box<dyn Error>> {
    let (name, rest) = line.split_once(" is ").ok_or(format!("bad line {line}"))?;
    let place = if let Some(coords) = rest.strip_prefix("at ") {
        Place::At(parse_point(coords)?)
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").ok_or(format!("bad line {line}"))?;
        Place::Between(a.to_string(), b.to_string())
    } else {
        let (offset, from) = rest
            .split_once(" from ")
            .ok_or(format!("bad line {line}"))?;
        Place::Offset(parse_point(offset)?, from.to_string())
    };
    Ok((name.to_string(), place))
}

fn parse_point(text: &str) -> Result<Point, Box<dyn Error>> {
    let (x, y) = text.split_once(',').ok_or(format!("bad point {text}"))?;
    Ok((x.trim().parse()?, y.trim().parse()?))
}

fn locate(
    name: &str,
    places: &HashMap<String, Place>,
    known: &mut HashMap<String, Point>,
) -> Result<Point, Box<dyn Error>> {
    if let Some(&point) = known.get(name) {
        return Ok(point);
    }
    let point = match places.get(name).ok_or(format!("unknown place {name}"))? {
        Place::At(point) => *point,
        Place::Offset((dx, dy), from) => {
            let (x, y) = locate(from, places, known)?;
            (x + dx, y + dy)
        }
        Place::Between(a, b) => {
            let (ax, ay) = locate(a, places, known)?;
            let (bx, by) = locate(b, places, known)?;
            ((ax + bx) / 2.0, (ay + by) / 2.0)
        }
    };
    known.insert(name.to_string(), point);
    Ok(point)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn locates_the_shovel_through_out_of_order_lines() {
        assert_eq!(part1(EXAMPLE).unwrap(), "10185,13797");
    }

    #[test]
    fn fails_when_the_shovel_depends_on_an_unknown_place() {
        assert!(part1("SHOVEL is +1,+1 from NOWHERE").is_err());
    }
}
