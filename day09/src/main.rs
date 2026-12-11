use std::collections::HashMap;
use std::fs;

enum ConnectionAvailability {
    YES,
    NO,
    MAYBE,
}

fn get_position_factor(i: usize, j: usize) -> u64 {
    (1 + i + j * 1000) as u64
}

fn calculate_print_cost(mainboard: &[Vec<char>]) -> u64 {
    let pricing = HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);
    (0..mainboard.len())
        .map(|i| {
            (0..mainboard[0].len())
                .map(|j| *pricing.get(&mainboard[i][j]).unwrap_or(&0) * get_position_factor(i, j))
                .sum::<u64>()
        })
        .sum()
}

fn build_mainboard(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

fn main() {
    let filename = "./day09/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let mainboard = build_mainboard(&input);

    println!("{input}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_position_factor_works() {
        assert_eq!(get_position_factor(0, 0), 1);
        assert_eq!(get_position_factor(1, 0), 2);
        assert_eq!(get_position_factor(10, 0), 11);
        assert_eq!(get_position_factor(0, 1), 1001);
        assert_eq!(get_position_factor(0, 12), 12001);
        assert_eq!(get_position_factor(34, 23), 23035);
    }

    #[test]
    fn test_calculate_print_cost_works() {
        let mainboard = build_mainboard("F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n");
        assert_eq!(calculate_print_cost(&mainboard), 290521);
        let mainboard = build_mainboard("F-7\n|#|\nL-J\n");
        assert_eq!(calculate_print_cost(&mainboard), 50104);
        let mainboard = build_mainboard(
            "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n",
        );
        assert_eq!(calculate_print_cost(&mainboard), 1853455);
    }
}
