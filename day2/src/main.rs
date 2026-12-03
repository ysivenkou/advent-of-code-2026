use std::fs;

fn maximize_travel_distance(program: &str) -> String {
    let mut instructions: Vec<char> = program.chars().collect();
    instructions.sort_by_key(|i| match i {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => panic!("Unknown waypoint color: {}", i),
    });
    instructions.into_iter().collect()
}

fn robot_travel_distance(program: &str) -> usize {
    let mut result = 0;
    let mut current_pos = 0;

    program
        .chars()
        .map(|c| {
            let new_pos = "roygbv"
                .find(c)
                .expect(&format!("Unknown waypoint color: {}", c));
            let temp = current_pos;
            current_pos = new_pos;
            (5 - temp + new_pos) % 6 + 1
        })
        .sum()
}

fn main() {
    let filepath = "./day2/input.txt";
    let input = fs::read_to_string(filepath).unwrap();

    let result = robot_travel_distance(&input);
    println!("{}", result);

    let result = robot_travel_distance(&maximize_travel_distance(&input));
    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_robot_travel_distance_works() {
        assert_eq!(robot_travel_distance("roygbv"), 11);
        assert_eq!(robot_travel_distance("vbgyor"), 30);
        assert_eq!(robot_travel_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_maximize_travel_distance_works() {
        let testcases = [
            ("rybryb", Some("rrbbyy".to_string()), 32),
            ("vrvbvg", Some("rvvvbg".to_string()), 33),
            ("groovyyoyo", None, 55),
            ("roygbvroygbvroygbv", None, 103),
        ];
        for testcase in testcases.iter() {
            let maximized = maximize_travel_distance(testcase.0);
            if let Some(ref expected) = testcase.1 {
                assert_eq!(&maximized, expected);
            }
            assert_eq!(robot_travel_distance(&maximized), testcase.2);
        }
    }
}
