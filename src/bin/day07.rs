use advent_of_code_2026::read_input;
use std::collections::HashMap;
use std::error::Error;

const EPSILON: f64 = 1e-9;

struct Equation {
    terms: Vec<(String, f64)>,
    equals: (f64, f64),
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(7, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    find(input, "SHOVEL")
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    find(input, "X")
}

fn find(input: &str, target: &str) -> Result<String, Box<dyn Error>> {
    let equations = input
        .lines()
        .map(parse_line)
        .collect::<Result<Vec<_>, _>>()?;

    let mut columns: HashMap<&str, usize> = HashMap::new();
    for equation in &equations {
        for (name, _) in &equation.terms {
            let next = columns.len();
            columns.entry(name.as_str()).or_insert(next);
        }
    }
    let unknowns = columns.len();
    let target_column = *columns
        .get(target)
        .ok_or(format!("unknown place {target}"))?;

    let mut matrix: Vec<Vec<f64>> = equations
        .iter()
        .map(|equation| {
            let mut row = vec![0.0; unknowns + 2];
            for (name, factor) in &equation.terms {
                row[columns[name.as_str()]] += factor;
            }
            row[unknowns] = equation.equals.0;
            row[unknowns + 1] = equation.equals.1;
            row
        })
        .collect();

    let pivots = reduce(&mut matrix, unknowns);
    let row = pivots[target_column].ok_or(format!("{target} cannot be pinned down"))?;
    let depends_on_free_place =
        (0..unknowns).any(|column| pivots[column].is_none() && matrix[row][column].abs() > EPSILON);
    if depends_on_free_place {
        return Err(format!("{target} cannot be pinned down").into());
    }
    Ok(format!(
        "{},{}",
        tidy(matrix[row][unknowns]),
        tidy(matrix[row][unknowns + 1])
    ))
}

fn reduce(matrix: &mut [Vec<f64>], unknowns: usize) -> Vec<Option<usize>> {
    let mut pivots = vec![None; unknowns];
    let mut next_row = 0;
    for column in 0..unknowns {
        let Some(best) = (next_row..matrix.len())
            .max_by(|&a, &b| matrix[a][column].abs().total_cmp(&matrix[b][column].abs()))
        else {
            break;
        };
        if matrix[best][column].abs() < EPSILON {
            continue;
        }
        matrix.swap(next_row, best);

        let scale = matrix[next_row][column];
        for value in matrix[next_row].iter_mut() {
            *value /= scale;
        }
        let pivot_row = matrix[next_row].clone();
        for (row_index, row) in matrix.iter_mut().enumerate() {
            let factor = row[column];
            if row_index == next_row || factor == 0.0 {
                continue;
            }
            for (value, pivot_value) in row.iter_mut().zip(&pivot_row) {
                *value -= factor * pivot_value;
            }
        }

        pivots[column] = Some(next_row);
        next_row += 1;
    }
    pivots
}

fn tidy(value: f64) -> f64 {
    let rounded = (value * 2.0).round() / 2.0;
    if (value - rounded).abs() < 1e-6 {
        rounded + 0.0
    } else {
        value
    }
}

fn parse_line(line: &str) -> Result<Equation, Box<dyn Error>> {
    let (name, rest) = line.split_once(" is ").ok_or(format!("bad line {line}"))?;
    let name = name.to_string();

    if let Some(coords) = rest.strip_prefix("at ") {
        return Ok(Equation {
            terms: vec![(name, 1.0)],
            equals: parse_point(coords)?,
        });
    }
    if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").ok_or(format!("bad line {line}"))?;
        let terms = vec![(name, 2.0), (a.to_string(), -1.0), (b.to_string(), -1.0)];
        return Ok(Equation {
            terms,
            equals: (0.0, 0.0),
        });
    }
    let (offset, from) = rest
        .split_once(" from ")
        .ok_or(format!("bad line {line}"))?;
    Ok(Equation {
        terms: vec![(name, 1.0), (from.to_string(), -1.0)],
        equals: parse_point(offset)?,
    })
}

fn parse_point(text: &str) -> Result<(f64, f64), Box<dyn Error>> {
    let (x, y) = text.split_once(',').ok_or(format!("bad point {text}"))?;
    Ok((x.trim().parse()?, y.trim().parse()?))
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

    #[test]
    fn locates_the_x() {
        let input = format!("{EXAMPLE}X is between A and F\n");
        assert_eq!(part2(&input).unwrap(), "10283,13762");
    }

    #[test]
    fn solves_places_that_depend_on_each_other() {
        let input = "A is at 0,0\nB is between A and C\nC is +4,+4 from B\nX is +1,+0 from C\n";
        assert_eq!(part2(input).unwrap(), "9,8");
    }
}
