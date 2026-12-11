use std::fs;

fn part_one(input: &str) -> i128 {
    let mut acc: i128 = 2026;

    for l in input.lines() {
        let tokens: Vec<&str> = l.split_whitespace().collect();

        if tokens.len() > 5 {
            let cmp_value = tokens[8].parse::<i128>().unwrap();
            if tokens[7] == ">" && acc <= cmp_value {
                continue;
            }
            if tokens[7] == "<" && acc >= cmp_value {
                continue;
            }
        }

        if tokens[2] == "acc" {
            acc += tokens[4].parse::<i128>().unwrap();
        } else {
            acc = tokens[2].parse::<i128>().unwrap() - acc;
        }
    }

    acc
}

fn main() {
    let filename = "./day11/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let result = part_one(&input);
    println!("{}", result);
}
