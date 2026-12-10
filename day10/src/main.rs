use std::collections::VecDeque;
use std::fs;

#[derive(Debug, PartialEq, Clone)]
enum GridCellType {
    Robot,
    Crystal,
    Path,
    Shelter,
}

#[derive(Debug, PartialEq, Clone)]
struct GridCell {
    cell_type: GridCellType,
    distance: Option<u64>,
}

impl GridCell {
    fn new(cell_type: GridCellType) -> Self {
        Self {
            cell_type,
            distance: None,
        }
    }

    fn from_char(c: char) -> Self {
        match c {
            '.' => Self::new(GridCellType::Path),
            '#' => Self::new(GridCellType::Crystal),
            '@' => Self::new(GridCellType::Robot),
            'S' => Self::new(GridCellType::Shelter),
            _ => panic!("Unknown cell type: {}", c),
        }
    }
}

type Coordinates = (usize, usize);

type Grid = Vec<Vec<GridCell>>;

fn parse_regions(input: &str) -> Vec<Grid> {
    input
        .split("\n\n")
        .filter(|&grid_str| grid_str != "")
        .map(|grid_str| parse_grid(grid_str))
        .collect()
}

fn parse_grid(input: &str) -> Grid {
    input
        .lines()
        .map(|l| l.chars().map(|c| GridCell::from_char(c)).collect())
        .collect()
}

fn find_robots(grid: &Grid) -> Vec<Coordinates> {
    (0..grid.len())
        .flat_map(|i| (0..grid[0].len()).map(move |j| (i, j)))
        .filter(|&(i, j)| grid[i][j].cell_type == GridCellType::Robot)
        .collect()
}

fn find_shelters(grid: &Grid) -> Vec<Coordinates> {
    (0..grid.len())
        .flat_map(|i| (0..grid[0].len()).map(move |j| (i, j)))
        .filter(|&(i, j)| grid[i][j].cell_type == GridCellType::Shelter)
        .collect()
}

fn bfs(grid: &mut Grid, start_positions: &[Coordinates]) {
    let mut queue: VecDeque<(Coordinates, u64)> = start_positions.iter().map(|&p| (p, 0)).collect();
    while let Some(((i, j), d)) = queue.pop_front() {
        if grid[i][j].cell_type == GridCellType::Crystal {
            continue;
        }
        if let Some(v) = grid[i][j].distance
            && v <= d
        {
            continue;
        }
        grid[i][j].distance = Some(d);
        let new_d = d + 1;
        queue.push_back(((i - 1, j), new_d));
        queue.push_back(((i + 1, j), new_d));
        queue.push_back(((i, j - 1), new_d));
        queue.push_back(((i, j + 1), new_d));
    }
}

fn main() {
    let filename = "./day10/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let mut regions: Vec<Grid> = parse_regions(&input);
    let result = regions
        .iter_mut()
        .map(|r| {
            let robots = find_robots(r);
            bfs(r, &robots);
            find_shelters(r)
                .iter()
                .map(|&(i, j)| r[i][j].distance.unwrap())
                .sum::<u64>()
        })
        .fold(1, |acc, x| acc * x);

    println!("{}", result);
}
