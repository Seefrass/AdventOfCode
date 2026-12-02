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
type T = Vec<u64>;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    data.split("\n")
        .map(|s| s.parse::<u64>().unwrap())
        .collect()
}

struct Solution {
    // shared data between part one and two goes here.
    sorted_ids: Vec<(u64, u64)>,
}

impl Solution {
    fn sort_ids_by_frequency(data: &T) -> Vec<(u64, u64)> {
        // count the number of occurences for every ID
        let mut id_map: HashMap<u64, u64> = HashMap::new();
        data.iter().for_each(|id| {
            id_map.entry(*id).and_modify(|e| *e += 1).or_insert(1);
        });

        // sort IDs by occurences in descending order
        let mut ids: Vec<(u64, u64)> = id_map.into_iter().collect();
        ids.sort_by(|(_, a), (_, b)| b.cmp(&a));
        ids
    }

    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let data = parse_file(filename);
        let sorted_ids = Self::sort_ids_by_frequency(&data);
        Solution { sorted_ids }
    }

    fn part_one(&self) -> u64 {
        let ids = &self.sorted_ids;
        assert!(ids.len() >= 3, "expected at least 3 unique IDs");
        ids[0..3].iter().fold(1, |acc, (x, _)| acc * x)
    }

    fn part_two(&self) -> u64 {
        let ids = &self.sorted_ids;
        assert!(ids.len() >= 3, "expected at least 3 unique IDs");
        ids[ids.len() - 3..].iter().fold(1, |acc, (x, _)| acc * x)
    }
}

/* -------------------------------------------------------------------------- */

fn main() {
    const FILENAME: &str = "input.txt";
    let sol = Solution::new(FILENAME);

    let before = Instant::now();
    let result = sol.part_one();
    println!(
        "Product of the three most common IDs:\t{}\tin {:?}",
        result,
        before.elapsed()
    );

    let before = Instant::now();
    let result = sol.part_two();
    println!(
        "Product of the three least common IDs:\t{}\tin {:?}",
        result,
        before.elapsed()
    );
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_one() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 186276;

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
        const EXPECTED: u64 = 193050;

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
