use std::collections::HashMap;
use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Clone)]
enum Instruction {
    Coordinates(i32, i32),
    Delta(String, i32, i32),
    Between(String, String),
}

struct PointInstruction {
    point_name: String,
    instruction: Instruction,
    applied: bool,
}

impl PointInstruction {
    fn new(point_name: String, instruction: Instruction) -> Self {
        Self {
            point_name,
            instruction,
            applied: false,
        }
    }
}

impl FromStr for PointInstruction {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<&str> = s.split_whitespace().collect();
        let point_name = tokens[0].to_string();
        if tokens[2] == "at" {
            let values: Vec<i32> = tokens[3].split(',').map(|v| v.parse().unwrap()).collect();
            Ok(Self::new(
                point_name,
                Instruction::Coordinates(values[0], values[1]),
            ))
        } else if tokens[3] == "from" {
            let values: Vec<i32> = tokens[2].split(',').map(|v| v.parse().unwrap()).collect();
            Ok(Self::new(
                point_name,
                Instruction::Delta(tokens[4].to_string(), values[0], values[1]),
            ))
        } else if tokens[2] == "between" {
            Ok(Self::new(
                point_name,
                Instruction::Between(tokens[3].to_string(), tokens[5].to_string()),
            ))
        } else {
            panic!("Unknown instruction type: {}", s);
        }
    }
}

fn build_map(input: &str) -> HashMap<String, (i32, i32)> {
    let mut points: HashMap<String, (i32, i32)> = HashMap::new();
    let mut instructions: Vec<PointInstruction> =
        input.lines().map(|l| l.parse().unwrap()).collect();
    for i in 0..instructions.len() {
        if let Instruction::Coordinates(x, y) = instructions[i].instruction {
            points.insert(instructions[i].point_name.clone(), (x, y));
            instructions[i].applied = true;
        }
    }

    let mut curr_points_len = points.len();

    loop {
        instructions
            .iter_mut()
            .filter(|i| !i.applied)
            .for_each(|i| {
                if let Instruction::Delta(ref name, dx, dy) = i.instruction {
                    if let Some((x, y)) = points.get(name) {
                        points.insert(i.point_name.clone(), (x + dx, y + dy));
                        i.applied = true
                    }
                    if let Some((x, y)) = points.get(&i.point_name) {
                        points.insert(name.clone(), (x - dx, y - dy));
                        i.applied = true
                    }
                }
                if let Instruction::Between(ref p1, ref p2) = i.instruction
                    && let Some((x1, y1)) = points.get(p1)
                    && let Some((x2, y2)) = points.get(p2)
                {
                    points.insert(i.point_name.clone(), ((x1 + x2) / 2, (y1 + y2) / 2));
                    i.applied = true
                }
            });
        if curr_points_len == points.len() {
            break;
        }
        curr_points_len = points.len();
    }
    points
}

fn find_item(points_map: &HashMap<String, (i32, i32)>, item_name: &str) -> String {
    if let Some(&result) = points_map.get(item_name) {
        format!("{},{}", result.0, result.1)
    } else {
        panic!("Couldn't find {}!!!", item_name)
    }
}

fn main() {
    let filename = "./day7/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let points_map = build_map(&input);

    let result = find_item(&points_map, "SHOVEL");
    println!("{}", result);

    let result = find_item(&points_map, "X");
    println!("{}", result);
}
