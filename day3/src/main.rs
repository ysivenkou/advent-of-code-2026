use std::fs;
use std::str::FromStr;

struct ForestMap {
    data: Vec<Vec<char>>,
    n: usize,
    m: usize,
}

impl FromStr for ForestMap {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let data: Vec<Vec<char>> = s.lines().map(|l| l.chars().collect()).collect();
        Ok(Self {
            n: data.len(),
            m: data[0].len(),
            data,
        })
    }
}

impl ForestMap {
    fn find_squares(&self) -> u32 {
        let mut result = 0;
        for i in 0..self.n {
            for j in 0..self.m {
                if self.data[i][j] == '.' {
                    continue;
                }
                let mut square_size = 1;
                while i + square_size < self.n && j + square_size < self.m {
                    if self.data[i + square_size][j] == '#'
                        && self.data[i][j + square_size] == '#'
                        && self.data[i + square_size][j + square_size] == '#'
                    {
                        result += 1;
                    }
                    square_size += 1;
                }
            }
        }
        result
    }

    fn find_squares_with_rotated(&self) -> u32 {
        let mut result = 0;
        for i in 0..self.n {
            for j in 0..self.m {
                if self.data[i][j] == '.' {
                    continue;
                }
                for i2 in (i..self.n) {
                    for j2 in (j + 1..self.m) {
                        if self.data[i2][j2] == '.' {
                            continue;
                        } else {
                            let a = (i2 - i) as i32;
                            let b = (j2 - j) as i32;

                            let i3 = i2 as i32 + b;
                            let j3 = j2 as i32 - a;

                            let i4 = i3 - a;
                            let j4 = j3 - b;

                            if 0 <= i3
                                && i3 < self.n as i32
                                && 0 <= j3
                                && j3 <= self.m as i32
                                && 0 <= i4
                                && i4 < self.n as i32
                                && 0 <= j4
                                && j4 <= self.m as i32
                            {
                                let i3 = i3 as usize;
                                let j3 = j3 as usize;
                                let i4 = i4 as usize;
                                let j4 = j4 as usize;

                                if self.data[i3][j3] == '#' && self.data[i4][j4] == '#' {
                                    result += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        result
    }
}

fn make_map(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

fn main() {
    let filepath = "./day3/input.txt";
    let input = fs::read_to_string(filepath).unwrap();
    let forest_map = ForestMap::from_str(&input).unwrap();
    
    let result = forest_map.find_squares();
    println!("{}", result);  // 336

    let result = forest_map.find_squares_with_rotated();
    println!("{}", result);  // 1548
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_squares_works() {
        let testcases = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1),
            (".#..#\n.....\n.....\n.#..#\n.....\n", 1),
            (".....\n.....\n.##..\n.##..\n.....\n", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
            ("#..#\n.##.\n.##.\n#..#\n", 2),
            ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
            (
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
                2,
            ),
            (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
            ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5),
            ("#####\n#####\n#####\n#####\n#####\n", 30),
        ];
        for testcase in testcases {
            let forest_map = ForestMap::from_str(testcase.0).unwrap();
            assert_eq!(forest_map.find_squares(), testcase.1);
        }
    }

    #[test]
    fn test_find_squares_with_rotated_works() {
        let testcases = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1),
            (".#...\n....#\n.....\n#....\n...#.\n", 1),
            ("..#..\n.....\n#...#\n.....\n..#..\n", 1),
            ("....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n", 1),
            
            ("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n", 6),
            ("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n", 6),

            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5),
            
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
                196,
            ),
        ];
        for testcase in testcases {
            let forest_map = ForestMap::from_str(testcase.0).unwrap();
            assert_eq!(forest_map.find_squares_with_rotated(), testcase.1);
        }
    }
}
