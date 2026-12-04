use std::{collections::HashMap, fs::File, io::Read, time::Instant};

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
///
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = Vec<String>;
type U = String;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> (T, U) {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    let result1 = data.split("\n").map(|s|s.to_owned()).collect();
    let result2 = data.replace("\n", "");

    (result1, result2)    
}

struct Solution {
    // shared data between part one and two goes here.
    data: T,
    string: U,
}

impl Solution {
    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let (data, string) = parse_file(filename);
        Solution { data, string }
    }

    fn required_instructions(s: &String) -> u64 {
            'outer: for num_buckets in 1..=s.len() {                
                let mut map = HashMap::with_capacity(num_buckets);
                for (idx, c) in s.chars().into_iter().enumerate() {
                    if c == '?' {
                        continue;
                    }
                    if let Some(other) = map.insert(idx % num_buckets, c) {
                        if other != c {
                            continue 'outer;
                        }
                    }
                }

                return num_buckets as u64
            }
            unreachable!()
    }

    fn part_one(&self) -> u64 {
        self.data.iter().map(|s| Self::required_instructions(s)).sum()
    }

    fn part_two(&self) -> u64 {
        Self::required_instructions(&self.string)
    }
}

/* -------------------------------------------------------------------------- */

fn main() {
    const FILENAME: &str = "input.txt";
    let sol = Solution::new(FILENAME);

    let before = Instant::now();
    let result = sol.part_one();
    println!("result one:\t{}\tin {:?}", result, before.elapsed());

    let before = Instant::now();
    let result = sol.part_two();
    println!("result two:\t{}\tin {:?}", result, before.elapsed());
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_one() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 16;

        let solution = Solution::new(FILENAME);
        let result = solution.part_one();

        assert!(
            EXPECTED == result,
            "expected {} but got {}",
            EXPECTED,
            result
        );
    }

    #[test]
    fn test_example_part_two() {
        const FILENAME: &str = "example2.txt";
        const EXPECTED: u64 = 16;
        
        let solution = Solution::new(FILENAME);
        let result = solution.part_two();

        assert!(
            EXPECTED == result,
            "expected {} but got {}",
            EXPECTED,
            result
        );
    }
}
