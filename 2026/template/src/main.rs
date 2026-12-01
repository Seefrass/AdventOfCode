use std::{fs::File, io::Read};

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
/// 
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = (); // TODO: find suitable type

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    let _ = data;
    todo!()
}

fn part_one(data : &mut T) -> u64 {
    let _ = data;
    todo!()
}

fn part_two(data : &mut T) -> u64 {
    let _ = data;
    todo!()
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
        const EXPECTED: u64 = 0; // TODO: transfer solution from problem stmt

        let mut data = parse_file(FILENAME);
        let result = part_one(&mut data);

        assert!(EXPECTED == result, "expected {} but got {}", EXPECTED, result);
    }

    #[test]
    #[ignore = "part_two() not yet implemented."]
    fn test_example_part_two() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 0; // TODO: transfer solution from problem stmt

        let mut data = parse_file(FILENAME);
        let result = part_two(&mut data);

        assert!(EXPECTED == result, "expected {} but got {}", EXPECTED, result);
    }
}
