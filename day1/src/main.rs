use std::fs;
use std::collections::HashMap;

fn top_containers(containers: &Vec<i32>) -> i32 {
    let mut counter: HashMap<i32, i32> = HashMap::new();
    containers.iter().for_each(|&x| *counter.entry(x).or_insert(0) += 1);
    let mut counter: Vec<(i32, i32)> = counter.into_iter().collect();
    counter.sort_by(|a, b| a.1.cmp(&b.1));
    println!("{:?}", counter.iter().take(3).collect::<Vec<&(i32, i32)>>());
    counter.get(0).unwrap_or(&(0, 0)).0 * counter.get(1).unwrap_or(&(0, 0)).0 * counter.get(2).unwrap_or(&(0, 0)).0
}

fn main() {
    let filepath = "./day1/input.txt";
    let input = fs::read_to_string(filepath).unwrap();
    let containers: Vec<i32> = input.lines().map(|s| s.parse::<i32>().unwrap()).collect();

    let result = top_containers(&containers);
    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn test_top_containers_works() {
        assert_eq!(
            top_containers(
                &vec![
                    57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
                ]
            ),
            186276,
        )
    }
}
