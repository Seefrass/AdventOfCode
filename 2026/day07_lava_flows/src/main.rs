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
type T = HashMap<String, LocationType>; // TODO: find suitable type

#[derive(Clone)]
enum LocationType {
    At(i64, i64),
    From(String, (i64, i64)),
    Between(String, String),
}

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    data.split("\n").map(|s| {
        let (label, rest) = s.split_once(" ").unwrap();
        let label = label.to_string();
        let ltype = if rest.contains("at") {
            let (x, y) = rest.split(" ").skip(2).next().unwrap().split_once(",").unwrap();
            LocationType::At(x.parse::<i64>().unwrap(), y.parse::<i64>().unwrap())
        } else if rest.contains("from") {
            let contents : Vec<_> = rest.split(" ").collect();
            let other = contents[3].to_string();
            let (x, y) = contents[1].split_once(",").unwrap();
            LocationType::From(other, (x.parse().unwrap(), y.parse().unwrap()))
        } else if rest.contains("between") {
            let contents : Vec<_> = rest.split(" ").collect();
            LocationType::Between(contents[2].to_string(), contents[4].to_string())
        } else {
            panic!("invalid line in input!");
        };
        (label, ltype)
    }).collect()
}

struct Solution {
    // shared data between part one and two goes here.
    data: T,
    lcache : HashMap<String, (i64, i64)>
}

impl Solution {
    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let data = parse_file(filename);
        let lcache = HashMap::new();
        Solution { data, lcache }
    }

    fn find(&mut self, s : &str) -> (i64, i64) {
        // location is already in cache.
        if let Some(res) = self.lcache.get(s) {
            return *res;
        }
        dbg!(s);
        match self.data.clone().get(s).unwrap() {
            LocationType::At(x, y) => {
                self.lcache.insert(s.to_string(), (*x, *y));
                (*x, *y)
            },
            LocationType::From(other, (dx, dy)) => {
                let (x, y) = self.find(&other);
                let res = (x + dx, y + dy);
                self.lcache.insert(s.to_string(), res);
                res
            },
            LocationType::Between(other, another) => {
                let p1 = self.find(&other);
                let p2 = self.find(&another);    
                let res = ((p1.0 + p2.0) / 2, (p1.1 + p2.1) / 2);
                self.lcache.insert(s.to_string(), res);
                res
            }
        }
    }

    fn part_one(&mut self) -> (i64, i64) {
        self.find("SHOVEL")   
    }

    fn part_two(&mut self) -> (i64, i64) {
        // MSMWW is -14,-68 from X
        self.find("MSMWW")
    }
}

/* -------------------------------------------------------------------------- */

fn main() {
    const FILENAME: &str = "input.txt";
    let mut sol = Solution::new(FILENAME);

    let before = Instant::now();
    let result = sol.part_one();
    println!("result one:\t{:?}\tin {:?}", result, before.elapsed());

    let before = Instant::now();
    let result = sol.part_two();
    println!("result two:\t{:?}\tin {:?}", result, before.elapsed());
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_one() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: (i64, i64) = (10185,13797);

        let mut solution = Solution::new(FILENAME);
        let result = solution.part_one();

        assert!(
            EXPECTED == result,
            "expected {:?} but got {:?}",
            EXPECTED,
            result
        );
    }
}
