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
type T = (String, usize, usize); // TODO: find suitable type

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    let data: Vec<_> = data.split("\n").collect();
    let (_, seed) = data[0].split_once(" ").unwrap();
    let start = data[1].split_once(": ").unwrap().1.parse().unwrap();
    let length = data[2].split_once(": ").unwrap().1.parse().unwrap();

    (seed.to_string(), start, length)
}

struct Solution {
    // shared data between part one and two goes here.
    seed: String,
    start: usize,
    length: usize,
}

impl Solution {
    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let data = parse_file(filename);
        Solution {
            seed: data.0,
            start: data.1,
            length: data.2,
        }
    }

    // at step n PW has the length of seed.len() + \sum_1^n == seed.len() + n(n + 1)/2
    // for a password of length 100000000000000 we therefore need
    // n ~ 1.4 * 10^7 or about 14_000_000 steps!
    // using the same formula, we calculate that the reverse of the first n ~ 5291 steps
    // will be reused, if we want to actually store this we need at least 14MB of memory!
    fn generate_pw(&self, offset: usize) -> String {
        let mut pw = String::from(&self.seed);
        let mut pw_len = self.seed.len();

        for n in 1.. {
            if n % 100_000 == 0 {
                println!("Completed {} iterations!", n);
            }

            if pw_len + n >= offset + self.length {
                // PROBLEM PW is between the last two inserts!
                let append: String = pw[0..n].chars().rev().collect();
                // panics for part two :(
                return append[offset - pw_len - 1..offset - pw_len - 1 + self.length].to_string();
            }

            if n < 5500 {
                let append: String = pw[0..n].chars().rev().collect();
                pw.push_str(&append);
            }

            pw_len += n;
            pw.remove(0); // first character is no longer needed
                          // dbg!(&pw);
                          // dbg!(&li);
        }
        unreachable!()
    }

    // returns the value of the unfolded seed at index idx, starting at 0!
    fn seed_at(&self, idx: usize) -> char {
        // 1) figure out at which step n the variable is appended to the password
        //    NOTE: step n=0 means the idx is in the original seed!

        // length of password after n steps:
        //
        // seed.len() + 1 + 2 + ... + n
        //  == seed.len() + (n * (n + 1))/2        (gauss)
        //
        // solve the following equation for the minimum integer n to get the minimum
        // required steps such that idx is contained in the unfolded seed
        // NOTE: idx+1 because idx starts at 0, so we need at least idx+1 characters
        //
        // (idx + 1) >= seed.len() + (n * (n + 1))/2
        //
        // instead of solving the equation we use a while loop since i am not good
        // enough to find a numerical equation.
        let mut n = 0;
        let mut pw_len = self.seed.len();

        while pw_len < (idx + 1) {
            n += 1;
            pw_len = self.seed.len() + (n * (n + 1)) / 2;
        }

        if n == 0 {
            return self.seed.chars().nth(idx).unwrap().into();
        }

        // 2) figure out the local index n_idx of step n in which our character is in
        //
        // at step (n-1) the password had length pw_len - n

        let n_idx = idx - (pw_len - n);

        // since some step n=!0 produced our character we have to recursively find
        // the character from which we copied it in some previous step n'

        self.seed_at((n - 1) + ((n - 1) - n_idx))
    }

    fn part_one(&self) -> String {
        // -1 because start counts #characters and therefore begins with 1 not 0.
        ((self.start - 1)..(self.start - 1) + self.length)
            .map(|idx| self.seed_at(idx))
            .collect()
    }

    fn part_two(&self) -> String {
        let offset = 100_000_000_000_000;
        ((self.start + offset - 1)..(self.start + offset - 1) + self.length)
            .map(|idx| self.seed_at(idx))
            .collect()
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
        const EXPECTED: &str = "dceacbed";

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
        const EXPECTED: &str = "edebcaac"; // TODO: transfer solution from problem stmt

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
