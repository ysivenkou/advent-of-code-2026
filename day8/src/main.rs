use std::fs;

fn parse_input(input: &str) -> (String, usize, usize) {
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

fn generate_pass_string(seed: &str, max_length: usize) -> String {
    let mut pass_string: String = seed.to_string();

    let mut n = 1;

    while pass_string.len() < max_length {
        let suffix: String = pass_string[n - 1..2 * n - 1].chars().rev().collect();
        pass_string.push_str(&suffix);
        n += 1;
    }
    pass_string
}

fn get_password(seed: &str, start: usize, length: usize) -> String {
    let pass_string: String = generate_pass_string(seed, start + length);
    pass_string[start - 1..start + length - 1].to_string()
}

fn main() {
    let filename = "./day8/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let (seed, start, length) = parse_input(&input);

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
        assert_eq!(
            generate_pass_string("abcde", 68),
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc".to_string()
        )
    }

    #[test]
    fn test_get_password_works() {
        let (seed, start, length) = ("abcde".to_string(), 60, 8);
        assert_eq!(get_password(&seed, start, length), "dceacbed".to_string(),)
    }
}
