use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

fn parse_edges(input: &str) -> (usize, Vec<usize>) {
    let mut tokens = input.split('-');
    let source = tokens.next().unwrap().parse::<usize>().unwrap();
    let destinations: Vec<usize> = tokens
        .next()
        .unwrap()
        .split(',')
        .map(|d| d.parse::<usize>().unwrap())
        .collect();
    (source, destinations)
}

#[derive(Debug, PartialEq)]
struct GraphNode {
    edges: HashSet<usize>,
    corners_distance: [i32; 2],
}

impl GraphNode {
    fn new() -> Self {
        Self {
            edges: HashSet::new(),
            corners_distance: [-1; 2],
        }
    }
}

#[derive(Debug, PartialEq)]
struct LightGrid {
    graph: HashMap<usize, GraphNode>,
}

impl LightGrid {
    fn build(input: &str) -> Self {
        let mut graph = HashMap::new();
        input.lines().for_each(|l| {
            let edges = parse_edges(l);
            graph
                .entry(edges.0)
                .or_insert(GraphNode::new())
                .edges
                .extend(&edges.1);
            edges.1.iter().for_each(|&v| {
                graph
                    .entry(v)
                    .or_insert(GraphNode::new())
                    .edges
                    .insert(edges.0);
            });
        });
        Self { graph }
    }

    fn get_corners(&self) -> Vec<usize> {
        self.graph
            .iter()
            .filter(|(_, v)| v.edges.len() == 2)
            .map(|(&k, _)| k)
            .collect()
    }

    fn get_first_corner(&self) -> usize {
        self.get_corners()[0]
    }

    fn get_second_corner(&self) -> usize {
        let corners = self.get_corners();
        let max_distance = corners
            .iter()
            .map(|c| self.graph.get(c).unwrap().corners_distance[0])
            .max()
            .unwrap();
        *corners
            .iter()
            .filter(|c| {
                let d = self.graph.get(c).unwrap().corners_distance[0];
                d != 0 && d != max_distance
            })
            .next()
            .unwrap()
    }

    fn calculate_corner_distance(&mut self, corner_id: usize, distance_index: usize) {
        let mut queue = VecDeque::new();
        queue.push_back((corner_id, 0));
        while let Some((v, d)) = queue.pop_front() {
            let mut node = self.graph.get_mut(&v).unwrap();
            if node.corners_distance[distance_index] != -1 {
                continue;
            }
            node.corners_distance[distance_index] = d;
            node.edges.iter().for_each(|&new_v| {
                queue.push_back((new_v, d + 1));
            })
        }
    }

    fn find_center_node(&self) -> usize {
        *self
            .graph
            .iter()
            .filter(|(_, v)| {
                v.corners_distance[0] != -1 && v.corners_distance[0] == v.corners_distance[1]
            })
            .next()
            .unwrap()
            .0
    }
}

fn main() {
    let filename = "./day6/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let mut light_grid = LightGrid::build(&input);

    let first_corner = light_grid.get_first_corner();
    light_grid.calculate_corner_distance(first_corner, 0);
    let second_corner = light_grid.get_second_corner();
    light_grid.calculate_corner_distance(second_corner, 1);

    let result = light_grid.find_center_node();
    println!("{}", result);

    println!(
        "ID 1: {:?}",
        light_grid.graph.get(&1).unwrap().corners_distance
    );
    println!(
        "ID 2: {:?}",
        light_grid.graph.get(&1).unwrap().corners_distance
    );
    println!(
        "ID 3: {:?}",
        light_grid.graph.get(&1).unwrap().corners_distance
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_test_grid() -> LightGrid {
        LightGrid {
            graph: HashMap::from([
                (
                    1,
                    GraphNode {
                        edges: HashSet::from([3, 4, 6]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    2,
                    GraphNode {
                        edges: HashSet::from([5, 9]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    3,
                    GraphNode {
                        edges: HashSet::from([1, 8]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    4,
                    GraphNode {
                        edges: HashSet::from([1, 9]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    5,
                    GraphNode {
                        edges: HashSet::from([2, 6, 7]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    6,
                    GraphNode {
                        edges: HashSet::from([1, 5, 8, 9]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    7,
                    GraphNode {
                        edges: HashSet::from([5, 8]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    8,
                    GraphNode {
                        edges: HashSet::from([3, 6, 7]),
                        corners_distance: [-1, -1],
                    },
                ),
                (
                    9,
                    GraphNode {
                        edges: HashSet::from([2, 4, 6]),
                        corners_distance: [-1, -1],
                    },
                ),
            ]),
        }
    }

    #[test]
    fn test_parse_edges_works() {
        assert_eq!(parse_edges("7-8"), (7, vec![8]));
        assert_eq!(parse_edges("6-9,8"), (6, vec![9, 8]));
        assert_eq!(parse_edges("5-7,6,2"), (5, vec![7, 6, 2]));
    }

    #[test]
    fn test_build_graph_works() {
        assert_eq!(
            LightGrid::build("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"),
            get_test_grid(),
        )
    }

    #[test]
    fn test_get_corners_works() {
        let grid = get_test_grid();
        assert_eq!(
            grid.get_corners().into_iter().collect::<HashSet<_>>(),
            HashSet::from([2, 3, 4, 7])
        );
    }
}
