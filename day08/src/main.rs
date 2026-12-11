use std::fs;

fn parse_input(input: &str) -> (String, u64, u64) {
    let values: Vec<&str> = input
        .lines()
        .map(|l| l.split_whitespace().last().unwrap())
        .collect();
    (
        values[0].to_string(),
        values[1].parse().unwrap(),
        values[2].parse().unwrap(),
    )
}

fn generate_pass_string(seed: &str, last_iteration: usize) -> String {
    let mut pass_string: String = seed.to_string();

    let mut n = 1;
    while pass_string.len() < 2 * last_iteration {
        let suffix: String = pass_string[n - 1..2 * n - 1].chars().rev().collect();
        pass_string.push_str(&suffix);
        n += 1;
    }
    pass_string
}

fn get_generator_limits(seed_len: u64, max_length: u64) -> (usize, u64) {
    let mut n = 0;
    let mut size = seed_len;
    while size < max_length {
        n += 1;
        size += n;
    }
    (n as usize, size)
}

fn get_password(seed: &str, start: u64, length: u64) -> String {
    let min_required_len = start + length;
    let (last_iteration, total_len) = get_generator_limits(seed.len() as u64, min_required_len);
    let pass_string = generate_pass_string(seed, last_iteration);

    let mut right_offset = (total_len - min_required_len + 1) as usize;
    let mut n = last_iteration;

    let mut result = String::new();

    let length = length as usize;

    while result.len() < length {
        // right offset on the other side and with plus becase we're doing reverse
        let iteration_result = pass_string[n - 1 + right_offset..2 * n - 1]
            .chars()
            .rev()
            .collect::<String>();
        result = iteration_result + &result;
        right_offset = 0;
        n -= 1;
    }
    result[result.len() - length..].to_string()
}

fn main() {
    let filename = "./day08/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let (seed, start, length) = parse_input(&input);

    let result = get_password(&seed, start, length);
    println!("{}", result);

    let start = start + 100_000_000_000_000;
    let result = get_password(&seed, start, length);
    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input_works() {
        assert_eq!(
            parse_input("Seed: abcde\nPassword start: 60\nPassword length: 8\n"),
            ("abcde".to_string(), 60, 8),
        )
    }

    #[test]
    fn test_generate_pass_string_works() {
        assert_eq!(generate_pass_string("abcde", 1), "abcde".to_string());
        assert_eq!(generate_pass_string("abcde", 2), "abcde".to_string());
        assert_eq!(generate_pass_string("abcde", 3), "abcdea".to_string());
        assert_eq!(generate_pass_string("abcde", 4), "abcdeacb".to_string());
        assert_eq!(
            generate_pass_string("abcde", 11),
            "abcdeacbedccaedebcaecdebca".to_string()
        );
    }

    #[test]
    fn test_get_password_works() {
        let (seed, start, length) = ("abcde".to_string(), 60, 8);
        assert_eq!(get_password(&seed, start, length), "dceacbed".to_string(),);

        let (seed, start, length) = ("abcde".to_string(), 100_000_000_000_060, 8);
        assert_eq!(get_password(&seed, start, length), "edebcaac".to_string(),);
    }

    #[test]
    fn test_get_generator_limits_works() {
        assert_eq!(get_generator_limits(5, 68), (11, 71));
        assert_eq!(
            get_generator_limits(5, 100_000_000_000_060),
            (14_142_136, 100_000_012_392_321)
        );
    }
}
