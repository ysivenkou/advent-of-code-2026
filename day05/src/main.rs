use std::collections::HashSet;
use std::fs;
use std::num::ParseIntError;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum MicrowaveButton {
    Append(String),
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Backspace,
}

impl FromStr for MicrowaveButton {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let button = match s {
            "[oct]" => Self::Octal,
            "[bksp]" => Self::Backspace,
            s => {
                if s.contains("->") {
                    let a = s[1..s.find('-').unwrap()].to_string();
                    let b = s[s.find('>').unwrap() + 1..s.len() - 1].to_string();
                    Self::Replace(a, b)
                } else if let Some(i) = s.find('/') {
                    let a = s[i + 1..s.len() - 1].parse::<u32>()?;
                    Self::Divide(a)
                } else if let Some(i) = s.find('*') {
                    let a = s[i + 1..s.len() - 1].parse::<u32>()?;
                    Self::Multiply(a)
                } else {
                    let a = s[1..s.len() - 1].to_string();
                    Self::Append(a)
                }
            }
        };
        Ok(button)
    }
}

impl MicrowaveButton {
    fn apply_to(&self, s: &str) -> String {
        if s == "0" {
            match self {
                Self::Append(a) => a.clone(),
                Self::Replace(a, b) if a.to_string() == "0" => b.clone(),
                _ => s.to_string(),
            }
        } else {
            match self {
                Self::Append(a) => format!("{}{}", s, a),
                Self::Multiply(a) => (s.parse::<u32>().unwrap() * a).to_string(),
                Self::Divide(a) => (s.parse::<u32>().unwrap() / a).to_string(),
                Self::Replace(a, b) => s.to_string().replace(a, b),
                Self::Octal => format!("{:o}", s.parse::<u32>().unwrap()),
                Self::Backspace => {
                    if s.len() == 1 {
                        "0".to_string()
                    } else {
                        s[..s.len() - 1].to_string()
                    }
                }
            }
        }
    }
}

fn get_buttons_list(input: &str) -> Vec<MicrowaveButton> {
    input
        .split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

fn unique_values_sum(input: &str) -> u32 {
    const PUSHES: usize = 3;
    let buttons = get_buttons_list(input);
    let mut values: HashSet<String> = HashSet::from(["0".to_string()]);
    for _ in 0..PUSHES {
        let mut temp = HashSet::new();
        for v in values.iter() {
            for b in buttons.iter() {
                temp.insert(b.apply_to(&v));
            }
        }
        values = temp;
    }
    values.iter().map(|v| v.parse::<u32>().unwrap()).sum()
}

fn all_unique_values_sum(input: &str) -> u32 {
    let buttons = get_buttons_list(input);
    let mut values: HashSet<String> = HashSet::new();
    let mut queue = Vec::from(["0".to_string()]);
    while let Some(v) = queue.pop() {
        if values.contains(&v) {
            continue;
        }
        values.insert(v.clone());
        for b in buttons.iter() {
            let new_value = b.apply_to(&v);
            if new_value.len() < 5 {
                queue.push(new_value);
            }
        }
    }
    values.iter().map(|v| v.parse::<u32>().unwrap()).sum()
}

fn main() {
    let filename = "./day05/input.txt";
    let input = fs::read_to_string(filename).unwrap();

    let result = unique_values_sum(&input);
    println!("{}", result);

    let result = all_unique_values_sum(&input);
    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_buttons_works() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected = [
            MicrowaveButton::Append("9".to_string()),
            MicrowaveButton::Multiply(9),
            MicrowaveButton::Divide(2),
            MicrowaveButton::Replace("1".to_string(), "9".to_string()),
            MicrowaveButton::Octal,
            MicrowaveButton::Backspace,
        ];
        for (i, b) in input.split_whitespace().zip(expected) {
            assert_eq!(i.parse::<MicrowaveButton>().unwrap(), b);
        }
    }

    #[test]
    fn test_buttons_apply_to_with_zero_works() {
        let zero_string: String = "0".to_string();
        assert_eq!(
            MicrowaveButton::Append("3".to_string()).apply_to("0"),
            "3".to_string()
        );

        assert_eq!(MicrowaveButton::Multiply(3).apply_to("0"), zero_string);
        assert_eq!(MicrowaveButton::Divide(3).apply_to("0"), zero_string);

        assert_eq!(
            MicrowaveButton::Replace("3".to_string(), "5".to_string()).apply_to("0"),
            zero_string
        );
        assert_eq!(
            MicrowaveButton::Replace("0".to_string(), "5".to_string()).apply_to("0"),
            "5".to_string()
        );

        assert_eq!(MicrowaveButton::Octal.apply_to("0"), zero_string);
        assert_eq!(MicrowaveButton::Backspace.apply_to("0"), zero_string);
    }

    #[test]
    fn test_buttons_apply_to_with_non_zero_works() {
        assert_eq!(
            MicrowaveButton::Append("3".to_string()).apply_to("3"),
            "33".to_string()
        );

        assert_eq!(MicrowaveButton::Multiply(3).apply_to("2"), "6".to_string());
        assert_eq!(MicrowaveButton::Divide(3).apply_to("7"), "2".to_string());

        assert_eq!(
            MicrowaveButton::Replace("3".to_string(), "5".to_string()).apply_to("3453"),
            "5455".to_string(),
        );

        assert_eq!(MicrowaveButton::Octal.apply_to("173"), "255".to_string());

        assert_eq!(MicrowaveButton::Backspace.apply_to("32"), "3".to_string());
        assert_eq!(MicrowaveButton::Backspace.apply_to("3"), "0".to_string());
    }

    #[test]
    fn test_unique_values_sum_works() {
        assert_eq!(unique_values_sum("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_all_unique_values_sum_works() {
        assert_eq!(
            all_unique_values_sum("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            35332647
        );
    }
}
