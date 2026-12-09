use advent_of_code_2026::read_input;
use std::error::Error;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

type Graph = HashMap<u32, HashSet<u32>>;

fn main() -> Result<(), Box<dyn Error>> {
    let input = read_input(6, 1)?;
    println!("Part 1: {}", part1(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<String, Box<dyn Error>> {
    let graph = parse_graph(input)?;
    let corners: Vec<u32> = graph
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    if corners.len() != 4 {
        return Err(format!("expected 4 corners, found {}", corners.len()).into());
    }

    let distances: Vec<HashMap<u32, usize>> = corners
        .iter()
        .map(|&corner| distances_from(&graph, corner))
        .collect();

    let middle = graph
        .keys()
        .find(|light| {
            let first = distances[0].get(light);
            distances.iter().all(|d| d.get(light) == first)
        })
        .ok_or("no light is equally far from all corners")?;
    Ok(middle.to_string())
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

fn distances_from(graph: &Graph, start: u32) -> HashMap<u32, usize> {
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
}
