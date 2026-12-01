use std::{collections::HashMap, fs::File, io::Read};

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

    data.split("\n").map(|s|s.parse::<u64>().unwrap()).collect()
}

fn part_one(data : &mut T) -> u64 {
    let mut id_map : HashMap<u64, u64> = HashMap::new();
    data.iter().for_each(|id| {id_map.entry(*id).and_modify(|e| *e += 1).or_insert(1);});
    let mut pairs : Vec<(&u64, &u64)> = id_map.iter().collect();
    pairs.sort_by(|&(_, a), &(_, b)| (b).cmp(a));
    *pairs[0].0 * *pairs[1].0 * *pairs[2].0
}

fn part_two(data : &mut T) -> u64 {
    let mut id_map : HashMap<u64, u64> = HashMap::new();
    data.iter().for_each(|id| {id_map.entry(*id).and_modify(|e| *e += 1).or_insert(1);});
    let mut pairs : Vec<(&u64, &u64)> = id_map.iter().collect();
    pairs.sort_by(|&(_, a), &(_, b)| a.cmp(b));
    *pairs[0].0 * *pairs[1].0 * *pairs[2].0
}

/* -------------------------------------------------------------------------- */

fn main() {
    const FILENAME: &str = "input.txt";
    let mut data = parse_file(FILENAME);

    // shared data for both parts goes here!

    let result = part_one(&mut data.clone());
    println!("result one: {}", result);

    let result = part_two(&mut data);
    println!("result two: {}", result);
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_one() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 186276;

        let mut data = parse_file(FILENAME);
        let result = part_one(&mut data);

        assert!(EXPECTED == result, "expected {} but got {}", EXPECTED, result);
    }

    #[test]
    fn test_example_part_two() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 193050;

        let mut data = parse_file(FILENAME);
        let result = part_two(&mut data);

        assert!(EXPECTED == result, "expected {} but got {}", EXPECTED, result);
    }
}
