use std::{collections::HashSet, fs::File, io::Read, time::Instant};

#[derive(Clone, Copy, Debug)]
enum Operation {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace((u64, u64)),
    Octal,
    Delete,
}

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
///
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = Vec<Operation>;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    // improvised parsing, maybe just use regex crate...
    data.split(" ").map(|s| {
        let s = s.strip_circumfix("[", "]").unwrap();
        match s {
            "bksp" => return Operation::Delete,
            "oct" => return Operation::Octal,
            s if s.starts_with("*") => {
                let v = s[1..].parse::<u64>().unwrap();
                return Operation::Mul(v);
            },
            s if s.starts_with("/") => {
                let v = s[1..].parse::<u64>().unwrap();
                return Operation::Div(v);
            },
            s if s.contains("->") => {
                let (lhs, rhs) = s.split_once("->").unwrap();
                return Operation::Replace((lhs.parse::<u64>().unwrap(), rhs.parse::<u64>().unwrap()));    
            }
            s => {
                let v = s.parse::<u64>().unwrap();
                return Operation::Append(v);
            }
        }
    }).collect()
   }

struct Solution {
    // shared data between part one and two goes here.
    data: T,
}

impl Solution {
    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let data = parse_file(filename);
        Solution { data }
    }

    fn apply(v: u64, op : Operation) -> u64 {
        match op {
            Operation::Append(x) => {
                // this is just lazy, do this using arithmetics lol
                let mut v_str = v.to_string();
                v_str.push_str(&x.to_string());
                v_str.parse::<u64>().unwrap()
            },
            Operation::Mul(x) => v * x,
            Operation::Div(x) => v / x,
            Operation::Replace((x, y)) => {
                let v_str = v.to_string();
                let v_str = v_str.replace(&x.to_string(), &y.to_string());
                v_str.parse::<u64>().unwrap()
            },
            Operation::Delete => v / 10,
            Operation::Octal => {
                if v == 0 {
                    return 0;
                }
                let mut v_tmp = v;
                let mut v_str = String::new();
                while v_tmp != 0 {
                    v_str.push_str(&(v_tmp % 8).to_string());
                    v_tmp /= 8;
                }
                let v_str = v_str.chars().rev().collect::<String>();
                v_str.parse::<u64>().unwrap()
            }
            
        }
    }

    fn apply_four_digit(v : u64, op : Operation) -> Option<u64> {
        let result = Self::apply(v, op);
        if result > 9999 {
            return None;
        } else {
            return Some(result);
        }
    }

    fn part_one(&self) -> u64 {
        let mut results : HashSet<u64> = HashSet::new();
        results.insert(0u64);
        for _ in 0..3 {
            let mut tmp_results = HashSet::new();
            for r in results {
                for op in self.data.iter() {
                    tmp_results.insert(Self::apply(r, *op));   
                }
            }
            results = tmp_results;
        }
        results.iter().sum::<u64>()
    }

    fn part_two(&self) -> u64 {
        let mut complete : HashSet<u64> = HashSet::new();
        let mut todo : HashSet<u64> = HashSet::new();
        todo.insert(0);
        while !todo.is_empty() {
            let v = todo.iter().next().unwrap().clone();
            for op in self.data.iter() {
                if let Some(res) = Self::apply_four_digit(v, *op) {
                    if !complete.contains(&res) {
                        todo.insert(res);
                    }
                };
            }
            todo.remove(&v);
            complete.insert(v);
        }
        complete.iter().sum::<u64>()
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
        const EXPECTED: u64 = 4268; // TODO: transfer solution from problem stmt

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
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 35332647; // TODO: transfer solution from problem stmt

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
