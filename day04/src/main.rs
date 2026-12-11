use std::fs;

fn convert_to_long_barcode(input: &str) -> String {
    input.lines().collect()
}

fn barcode_print_cost(barcode: &str) -> usize {
    for mask_len in 1..=barcode.len() {
        let mut mask = vec![None; mask_len];
        let mut mask_found = true;
        for (i, c) in barcode.chars().enumerate() {
            if c == '?' {
                continue
            }
            let i_mask = i % mask_len;
            if let Some(v) = mask[i_mask] && v != c {
                mask_found = false;
                break;
            } else {
                mask[i_mask] = Some(c);
            }
        }
        if mask_found {
            return mask_len
        }
    }
    unreachable!()
}

fn total_barcodes_print_cost(input: &str) -> usize {
    input.lines().map(|barcode| barcode_print_cost(barcode)).sum()
}

fn main() {
    let filepath = "./day04/input.txt";
    let input = fs::read_to_string(filepath).unwrap();
    let input = input.trim();

    let result = total_barcodes_print_cost(&input);
    println!("{}", result);

    let result = barcode_print_cost(
        &convert_to_long_barcode(&input)
    );
    println!("{}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_barcode_print_cost_works() {
        assert_eq!(barcode_print_cost("rgbrgbrgbr"), 3);
        assert_eq!(barcode_print_cost("?rv"), 2);
        assert_eq!(barcode_print_cost("o??v???y"), 5);
        assert_eq!(barcode_print_cost("??bg?v??"), 4);
        assert_eq!(barcode_print_cost("??b?????"), 1);
        assert_eq!(barcode_print_cost("???"), 1);
    }

    #[test]
    fn test_total_barcodes_print_cost_works() {
        assert_eq!(
            total_barcodes_print_cost("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n"),
            16
        );
    }

    #[test]
    fn test_convert_to_long_barcode_words() {
        assert_eq!(
            convert_to_long_barcode("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n"),
            String::from("rgbrgbrgbr?rvo??v???y??bg?v????b????????")
        )
    }
}
