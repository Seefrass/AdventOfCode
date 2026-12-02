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
type T = Vec<char>;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    data.chars().collect()
}

fn waypoint_to_idx(w : char) -> isize {
    "roygbv".find(w).unwrap() as isize
}

fn part_one(data : &T) -> u64 {
    let mut cur = 'r';

    data.iter().fold(0, |acc, w|{
        let cur_idx = waypoint_to_idx(cur);
        let goal_idx = waypoint_to_idx(*w);
        if cur_idx < goal_idx {
            cur = *w;
            // dbg!("incremented no wrap: {}", goal_idx - cur_idx);
            return acc + goal_idx - cur_idx;
        } else {
            cur = *w;
            // dbg!("incremented wrap: {}", 6 + cur_idx - goal_idx);
            return acc + 6 - cur_idx + goal_idx; 
        }
    }) as u64
}

// note: a program that takes the robot furthest is sorted! just the way of ordering
// it is currently unclear:
// - first all reds, since we start with red: r*
// - then all violets, since jump from red to violet is the furthest r*v*...
// - continue in reverse order through roygbv using the same logic to end up at: r*v*b*g*y*o*
fn part_two(data : &T) -> u64 {
    let mut data = data.clone();
    data.sort_by(|&a, &b| {
        match (a, b) {
            ('r', _) => std::cmp::Ordering::Less,
            (_, 'r') => std::cmp::Ordering::Greater,
            (a, b) => waypoint_to_idx(b).cmp(&waypoint_to_idx(a)),
        }
    });
    part_one(&data)
}

/* -------------------------------------------------------------------------- */

fn main() {
    const FILENAME: &str = "input.txt";
    let data= parse_file(FILENAME);

    // shared data for both parts goes here!

    let result = part_one(&data);
    println!("result one: {}", result);

    let result = part_two(&data);
    println!("result two: {}", result);
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_one() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 16;
        
        let mut data = parse_file(FILENAME);
        let result = part_one(&mut data);

        assert!(EXPECTED == result, "expected {} but got {}", EXPECTED, result);
    }

    #[test]
    fn test_example_part_two() {
        const FILENAME: &str = "example1.txt";
        const EXPECTED: u64 = 32;

        let mut data = parse_file(FILENAME);
        let result = part_two(&mut data);

        assert!(EXPECTED == result, "expected {} but got {}", EXPECTED, result);
    }
}
