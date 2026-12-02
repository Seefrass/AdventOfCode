use std::{fs::File, io::Read, time::Instant};

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
///
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = Vec<char>; // TODO: find suitable type

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    data.chars().collect()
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

    fn waypoint_to_idx(w: char) -> usize {
        "roygbv".find(w).unwrap()
    }

    fn calculate_distance(data: &T) -> u64 {
        let mut cur = 'r';
        data.iter().fold(0, move |acc, w| {
            let cur_idx = Self::waypoint_to_idx(cur);
            let goal_idx = Self::waypoint_to_idx(*w);
            if cur_idx < goal_idx {
                cur = *w;
                return acc + goal_idx - cur_idx;
            } else {
                cur = *w;
                return acc + 6 - cur_idx + goal_idx;
            }
        }) as u64
    }

    fn part_one(&self) -> u64 {
        Self::calculate_distance(&self.data)
    }

    // NOTE: a program that takes the robot furthest is sorted! However the acutal
    // order of colors has to yet be determined:
    // - first all reds, since we start with red: r*...
    // - then all violets, since jump from red to violet is the furthest r*v*...
    // - continue in reverse order through roygbv using the same logic to end up at: r*v*b*g*y*o*
    fn part_two(&self) -> u64 {
        let mut data = self.data.clone();
        data.sort_by(|&a, &b| match (a, b) {
            ('r', _) => std::cmp::Ordering::Less,
            (_, 'r') => std::cmp::Ordering::Greater,
            (a, b) => Self::waypoint_to_idx(b).cmp(&Self::waypoint_to_idx(a)),
        });
        Self::calculate_distance(&data)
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
        const FILENAME: &str = "example1.txt";
        const EXPECTED: u64 = 32;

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
