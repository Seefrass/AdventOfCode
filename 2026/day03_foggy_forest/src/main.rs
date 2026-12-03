use std::{collections::HashSet, fs::File, io::Read, time::Instant};

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
///
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = HashSet<(i32, i32)>;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */
    let mut result = HashSet::new();

    let mut y = 0;
    data.split("\n")
        .for_each(|l| {
            for x in 0..l.len() {
                if l.get(x..=x).unwrap() == "#" {
                    result.insert((x as i32, y)); // TODO: how to do this properly?
                } 
            };
            y +=1;
            });

    result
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

    /// A square is defined like this
    ///
    /// c1 --- c2
    /// |      |
    /// |      |
    /// c4 --- c3 
    ///
    /// where c1 is always the top-left corner i.e. argmin_y c(x, y) \in Corners
    fn part_one(&self) -> u64 {
        let mut result = 0;
        for c1 in self.data.iter() {
            for c2 in self.data.iter().filter(|(x, y)| *x > c1.0 && *y == c1.1) {
                let (c3, c4) = Self::remaining_corners(c1, c2);
                if self.data.contains(&c3) && self.data.contains(&c4) {
                    result += 1;
                }
            } 
        }
        result
    }

    /// since we know two corners of the square we can calculate the rest.
    fn remaining_corners(c1 : &(i32, i32), c2 : &(i32, i32)) -> ((i32, i32), (i32, i32)) {
        let diff = (c2.0 - c1.0, c2.1 - c1.1); // == c2 - c1
        let c4 = (c1.0 - diff.1, c1.1 + diff.0); // ==
        let c3 = (c4.0 + diff.0, c4.1 + diff.1); // == c4 + diff
        (c3, c4)
    }

    /// I have the following idea:
    /// For every tree t1, check a square area to its right area for another tree
    /// t2. using the difference in coordinates of t1 and t2 we can then check if
    /// the required trees t3 and t4 exist.
    /// 
    /// .#???
    /// ..??#
    /// ..???
    /// #....
    /// ...#.
    /// 
    /// (?) marks the area that needs to be checked for t1 at (1, 0), it finds
    /// t2 at (4, 1) and using the differences we check for:
    /// > (t1.x - t2.y, ) = (1 - 0)
    /// >
    ///
    /// we can optimize the search area even further depending on the position
    /// of t1.
    /// in +x direction (to the right) we always need to look min((size.x - 1) - t1.x, (size.y - 1) - t1.y)
    /// in +y direction (down) we always need to look min((size.y - 1) - t1.y, t1.x)
    /// in the example
    /// >min(3, 4) = 3 in x direction 
    /// >min(4, 1) = +1 in y direction
    ///
    /// .#???
    /// ..??#
    /// .....
    /// #....
    /// ...#.
    ///
    /// NOTE: 0 in x direction = search nothing
    /// however +0 in y direction = still search x along x axis!
    fn part_two(&self) -> u64 {
        let mut result = 0;
        for c1 in self.data.iter() {
            for c2 in self.data.iter().filter(|(x, y)| *x > c1.0 && *y >= c1.1) {
                let (c3, c4) = Self::remaining_corners(c1, c2);
                if self.data.contains(&c3) && self.data.contains(&c4) {
                    result += 1;
                }
            } 
        }
        result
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
    fn test_example1_part_one() {
        const FILENAME: &str = "example1.txt";
        const EXPECTED: u64 = 1; // TODO: transfer solution from problem stmt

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
    fn test_example2_part_one() {
        const FILENAME: &str = "example2.txt";
        const EXPECTED: u64 = 1; // TODO: transfer solution from problem stmt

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
    fn test_example3_part_one() {
        const FILENAME: &str = "example3.txt";
        const EXPECTED: u64 = 2; // TODO: transfer solution from problem stmt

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
    fn test_example4_part_one() {
        const FILENAME: &str = "example4.txt";
        const EXPECTED: u64 = 5; // TODO: transfer solution from problem stmt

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
    fn test_example5_part_one() {
        const FILENAME: &str = "example5.txt";
        const EXPECTED: u64 = 30; // TODO: transfer solution from problem stmt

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
    fn test_example4_part_two() {
        const FILENAME: &str = "example4.txt";
        const EXPECTED: u64 = 6; // TODO: transfer solution from problem stmt

        let solution = Solution::new(FILENAME);
        let result = solution.part_two();

        assert!(
            EXPECTED == result,
            "expected {} but got {}",
            EXPECTED,
            result
        );
    }

    #[test]
    fn test_example2_part_two() {
        const FILENAME: &str = "example2.txt";
        const EXPECTED: u64 = 5; // TODO: transfer solution from problem stmt

        let solution = Solution::new(FILENAME);
        let result = solution.part_two();

        assert!(
            EXPECTED == result,
            "expected {} but got {}",
            EXPECTED,
            result
        );
    }

    #[test]
    fn test_example6_part_two() {
        const FILENAME: &str = "example6.txt";
        const EXPECTED: u64 = 196; // TODO: transfer solution from problem stmt

        let solution = Solution::new(FILENAME);
        let result = solution.part_two();

        assert!(
            EXPECTED == result,
            "expected {} but got {}",
            EXPECTED,
            result
        );
    }

    #[test]
    fn test_example7_part_two() {
        const FILENAME: &str = "example7.txt";
        const EXPECTED: u64 = 6; // TODO: transfer solution from problem stmt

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
