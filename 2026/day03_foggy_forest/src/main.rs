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
type T = Vec<Vec<bool>>;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    data.split("\n")
        .map(|l| l.chars().map(|c| if c == '#' {true} else {false}).collect())
        .collect()
}

fn get_first_tree_idx(v: &Vec<bool>) -> Option<usize>{
    v.iter().position(|&t| t)
}

/// gets the index of the next tree staring from idx
fn get_next_tree_idx(v: &Vec<bool>, idx : usize) -> Option<usize>{
    v.iter().enumerate().position(|(i, &t)| i >= idx && t)
}

struct Solution {
    // shared data between part one and two goes here.
    data: T,
    size: usize
}

impl Solution {
    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let data = parse_file(filename);
        let size = data.len();
        Solution { data, size }
    }

    fn part_one(&self) -> u64 {
        let mut result = 0;
        for i in 0..self.size {
            let mut start_t1 = 0;
            while let Some(t1) = get_next_tree_idx(&self.data[i], start_t1) {
                let mut start_t2 = t1 + 1;
                while let Some(t2) = get_next_tree_idx(&self.data[i], start_t2) {
                    let row = i + (t2 - t1); 
                    if row < self.size {
                        if self.data[row][t1] && self.data[row][t2] {
                            result += 1;
                            // dbg!("Square: t1:{}, t2:{}, t3:{}, t4:{}", (i, t1), (i, t2), (row, t1), (row, t2));
                        }
                    } 
                    start_t2 = t2 + 1; 
                };
                start_t1 = t1 + 1;
            }
        }
        result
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
        for y in 0..self.size {
            for x in 0..self.size {
                if self.data[y][x] {
                    let t1 = (x, y); // we found our first tree
                    for t2 in Self::find_suitable_t2s(&self, t1) {
                        let Some(t3) = self.calculate_t3(t1, t2) else {
                            continue;
                        };
                        let Some(t4) = self.calculate_t4(t1, t2) else {
                            continue;
                        };
                        if self.data[t3.1][t3.0] && self.data[t4.1][t4.0] {
                            result += 1;
                        }
                        // println!("found square: {:?}, {:?}, {:?}, {:?}", t1, t2, t3, t4);
                    }
                }                
            }
        }
        result
    }

    fn calculate_t3(&self, t1 : (usize, usize), t2 : (usize, usize)) -> Option<(usize, usize)>{
        let x_diff = t2.0 - t1.0;
        let y_diff = t2.1 - t1.1;

        if t2.0 < y_diff {
            return None;
        }
        let x = t2.0 - y_diff;

        let y = t2.1 + x_diff;
        if y >= self.size {
            return None;
        }
        
        Some((x, y))
    }

    fn calculate_t4(&self, t1 : (usize, usize), t2 : (usize, usize)) -> Option<(usize, usize)>{
        let x_diff = t2.0 - t1.0;
        let y_diff = t2.1 - t1.1;

        if t1.0 < y_diff {
            return None;
        }
        let x = t1.0 - y_diff;

        let y = t1.1 + x_diff;
        if y >= self.size {
            return None;
        }
        
        Some((x, y))
    }

    fn find_suitable_t2s(&self, t1 : (usize, usize)) -> Vec<(usize, usize)> {
        let mut result = Vec::new();

        // =(t1.1 + std::cmp::min((self.size - 1) - t1.1, t1.0)) 
        // t1.0+1..std::cmp::min((self.size - 1) - t1.0, (self.size - 1) - t1.1) 
        for y in t1.1..self.size{
           for x in t1.0+1..self.size{
               if y < self.size && x < self.size {
                   if self.data[y][x] {
                       result.push((x, y));
                   }   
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
