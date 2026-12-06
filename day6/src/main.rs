use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;
use std::fs;
use std::ops::{Add, Sub};

fn parse_edges(input: &str) -> (i32, Vec<i32>) {
    let mut tokens = input.split('-');
    let source = tokens.next().unwrap().parse().unwrap();
    let destinations: Vec<i32> = tokens
        .next()
        .unwrap()
        .split(',')
        .map(|d| d.parse().unwrap())
        .collect();
    (source, destinations)
}

#[derive(Debug, PartialEq)]
struct GraphNode {
    edges: HashSet<i32>,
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
    graph: HashMap<i32, GraphNode>,
    corners: [i32; 4],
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
        let mut corners: [i32; 4] = graph
            .iter()
            .filter(|(_, v)| v.edges.len() == 2)
            .map(|(&k, _)| k)
            .collect::<Vec<i32>>()
            .try_into()
            .unwrap();
        corners.sort();
        Self { graph, corners }
    }

    fn reset_corner_distances(&mut self, distance_index: usize) {
        self.graph.values_mut().for_each(|v| {
            v.corners_distance[distance_index] = -1;
        })
    }

    fn get_neighbour_corners(&self) -> [i32; 2] {
        let max_distance = self
            .corners
            .iter()
            .map(|c| self.graph.get(c).unwrap().corners_distance[0])
            .max()
            .unwrap();
        self.corners
            .iter()
            .filter(|c| {
                let d = self.graph.get(c).unwrap().corners_distance[0];
                d != 0 && d != max_distance
            })
            .map(|&c| c)
            .collect::<Vec<i32>>()
            .try_into()
            .unwrap()
    }

    fn calculate_corner_distances(&mut self, corner_id: i32, distance_index: usize) {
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

    fn find_center_node(&self, n: i32) -> i32 {
        *self
            .graph
            .iter()
            .filter(|(_, v)| {
                v.corners_distance[0] == n && v.corners_distance[0] == v.corners_distance[1]
            })
            .next()
            .unwrap()
            .0
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Vector2D {
    x: i32,
    y: i32,
}

impl Vector2D {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl Sub for Vector2D {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Add for Vector2D {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl fmt::Display for Vector2D {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl From<[i32; 2]> for Vector2D {
    fn from(value: [i32; 2]) -> Self {
        Self::new(value[0], value[1])
    }
}

fn get_coordinates_from_corner_distances(n: i32, d1: i32, d2: i32) -> Vector2D {
    let row = (d1 + d2 - n) >> 1;
    let col = d1 - row;
    Vector2D::new(row, col)
}

fn main() {
    let filename = "./day6/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let mut light_grid = LightGrid::build(&input);

    let first_corner = light_grid.corners[0];
    light_grid.calculate_corner_distances(first_corner, 0);
    let second_corner = light_grid.get_neighbour_corners()[0];
    light_grid.calculate_corner_distances(second_corner, 1);

    let n = light_grid
        .graph
        .get(&second_corner)
        .unwrap()
        .corners_distance[0];

    let result = light_grid.find_center_node(n);
    println!("{}", result);

    let anchor1 = Vector2D::new(47, 30);
    let anchor2 = Vector2D::new(29, 59);
    let anchor3 = Vector2D::new(56, 35);

    let corners = light_grid.corners;
    'outer: for c1 in corners {
        light_grid.reset_corner_distances(0);
        light_grid.calculate_corner_distances(c1, 0);
        let neighbour_corners = light_grid.get_neighbour_corners();
        for c2 in neighbour_corners {
            light_grid.reset_corner_distances(1);
            light_grid.calculate_corner_distances(c2, 1);

            let distances1 = light_grid.graph.get(&1).unwrap().corners_distance;
            let coord1 = get_coordinates_from_corner_distances(n, distances1[0], distances1[1]);

            let distances2 = light_grid.graph.get(&2).unwrap().corners_distance;
            let coord2 = get_coordinates_from_corner_distances(n, distances2[0], distances2[1]);

            let distances3 = light_grid.graph.get(&3).unwrap().corners_distance;
            let coord3 = get_coordinates_from_corner_distances(n, distances3[0], distances3[1]);

            let diff1 = coord1 - anchor1;

            if diff1 == coord2 - anchor2 && diff1 == coord3 - anchor3 {
                let target_distances = light_grid.graph.get(&2026).unwrap().corners_distance;
                let target_coord = get_coordinates_from_corner_distances(
                    n,
                    target_distances[0],
                    target_distances[1],
                );
                let result = target_coord - diff1;
                println!("{}", result);
                break 'outer;
            }
        }
    }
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
            corners: [2, 3, 4, 7],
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
    fn test_reset_corner_distances_works() {
        let mut light_grid = get_test_grid();
        for i in (0..2) {
            light_grid
                .graph
                .values_mut()
                .for_each(|v| v.corners_distance[i] = 3);
            light_grid.reset_corner_distances(i);
            for v in light_grid.graph.values() {
                assert_eq!(v.corners_distance[i], -1);
            }
        }
    }

    #[test]
    fn test_calculate_corner_distances_works() {
        let mut light_grid = get_test_grid();
        let expected = [
            [3, 0, 4, 2, 1, 2, 2, 3, 1], // 2
            [1, 4, 0, 2, 3, 2, 2, 1, 3], // 3
            [1, 2, 2, 0, 3, 2, 4, 3, 1], // 4
            [3, 2, 2, 4, 1, 2, 0, 1, 3], // 7
        ];
        for i in (0..2) {
            for (&c, e) in [2, 3, 4, 7].iter().zip(expected) {
                light_grid.reset_corner_distances(i);
                light_grid.calculate_corner_distances(c, i);
                for j in 1..10 {
                    assert_eq!(
                        light_grid.graph.get(&(j as i32)).unwrap().corners_distance[i],
                        e[j - 1]
                    )
                }
            }
        }
    }

    #[test]
    fn test_get_neighbour_corners_works() {
        let mut light_grid = get_test_grid();
        let expected = [[4, 7], [4, 7], [2, 3], [2, 3]];
        for (&c, e) in [2, 3, 4, 7].iter().zip(expected) {
            light_grid.reset_corner_distances(0);
            light_grid.calculate_corner_distances(c, 0);
            assert_eq!(light_grid.get_neighbour_corners(), e);
        }
    }

    #[test]
    fn test_find_center_node_works() {
        let mut light_grid = get_test_grid();
        let first_corner = light_grid.corners[0];
        light_grid.calculate_corner_distances(first_corner, 0);
        let second_corner = light_grid.get_neighbour_corners()[0];
        light_grid.calculate_corner_distances(second_corner, 1);

        let n = light_grid
            .graph
            .get(&second_corner)
            .unwrap()
            .corners_distance[0];

        let center_node = light_grid.find_center_node(n);
        assert_eq!(center_node, 6);
    }
}
