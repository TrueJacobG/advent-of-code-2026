use advent_of_code_2026::read_input;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::error::Error;

type Graph = HashMap<u32, HashSet<u32>>;
type Point = (i64, i64);

const ANCHORS: [(u32, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(6, 1)?;
    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let (positions, side) = grid_positions(&parse_graph(input)?)?;
    let middle = (side / 2, side / 2);
    let light = positions
        .iter()
        .find(|(_, position)| **position == middle)
        .map(|(light, _)| light)
        .ok_or("no light in the middle")?;
    Ok(light.to_string())
}

fn part2(input: &str) -> Result<String, Box<dyn Error>> {
    place_light(input, &ANCHORS, 2026)
}

fn place_light(
    input: &str,
    anchors: &[(u32, Point)],
    light: u32,
) -> Result<String, Box<dyn Error>> {
    let (positions, _) = grid_positions(&parse_graph(input)?)?;
    let local = |id: u32| {
        positions
            .get(&id)
            .copied()
            .ok_or(format!("unknown light {id}"))
    };

    let [(id1, w1), (id2, w2), (id3, w3)] = anchors else {
        return Err("need exactly three anchors".into());
    };
    let l1 = local(*id1)?;
    let u = minus(local(*id2)?, l1);
    let v = minus(local(*id3)?, l1);
    let p = minus(local(light)?, l1);

    let det = u.0 * v.1 - v.0 * u.1;
    if det == 0 {
        return Err("anchors are on one line".into());
    }
    let along_u = v.1 * p.0 - v.0 * p.1;
    let along_v = u.0 * p.1 - u.1 * p.0;
    let (to2, to3) = (minus(*w2, *w1), minus(*w3, *w1));
    let x = to2.0 * along_u + to3.0 * along_v;
    let y = to2.1 * along_u + to3.1 * along_v;
    if x % det != 0 || y % det != 0 {
        return Err("light does not land on whole coordinates".into());
    }
    Ok(format!("{},{}", w1.0 + x / det, w1.1 + y / det))
}

fn minus(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}

fn grid_positions(graph: &Graph) -> Result<(HashMap<u32, Point>, i64), Box<dyn Error>> {
    let corners: Vec<u32> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    let Some(&origin) = corners.first() else {
        return Err("no corners".into());
    };
    if corners.len() != 4 {
        return Err(format!("expected 4 corners, found {}", corners.len()).into());
    }

    let from_origin = distances_from(graph, origin);
    let (side, next_corner) = corners[1..]
        .iter()
        .filter_map(|corner| Some((*from_origin.get(corner)?, *corner)))
        .min()
        .ok_or("corners are not connected")?;
    let from_next = distances_from(graph, next_corner);

    let mut positions = HashMap::new();
    for light in graph.keys() {
        let (Some(&a), Some(&b)) = (from_origin.get(light), from_next.get(light)) else {
            return Err(format!("light {light} is not connected").into());
        };
        let col = (a - b + side) / 2;
        positions.insert(*light, (a - col, col));
    }
    Ok((positions, side))
}

fn parse_graph(input: &str) -> Result<Graph, Box<dyn Error>> {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (light, neighbors) = line.split_once('-').ok_or(format!("bad line {line}"))?;
        let light: u32 = light.parse()?;
        for neighbor in neighbors.split(',') {
            let neighbor: u32 = neighbor.parse()?;
            graph.entry(light).or_default().insert(neighbor);
            graph.entry(neighbor).or_default().insert(light);
        }
    }
    Ok(graph)
}

fn distances_from(graph: &Graph, start: u32) -> HashMap<u32, i64> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(light) = queue.pop_front() {
        let distance = distances[&light];
        for &neighbor in &graph[&light] {
            if let Entry::Vacant(slot) = distances.entry(neighbor) {
                slot.insert(distance + 1);
                queue.push_back(neighbor);
            }
        }
    }
    distances
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_light_in_the_middle_of_the_grid() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        assert_eq!(part1(input).unwrap(), "6");
    }

    #[test]
    fn rejects_a_graph_without_four_corners() {
        assert!(part1("1-2\n").is_err());
    }

    #[test]
    fn places_a_light_after_lining_up_the_anchors() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        assert_eq!(place_light(input, &anchors, 7).unwrap(), "12,22");
        assert_eq!(place_light(input, &anchors, 1).unwrap(), "11,20");
    }
}
