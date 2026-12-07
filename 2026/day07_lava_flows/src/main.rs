use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Read,
    time::Instant,
};

use microlp::{ComparisonOp, OptimizationDirection, Problem, Variable};

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
///
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = Vec<String>;

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */
    data.split("\n").map(|s| s.to_string()).collect()
}

struct Solution {
    data: T,
}

impl Solution {
    /// create a new solution instance. If new shared data is added this method
    /// needs to be modified as well.
    fn new(filename: &str) -> Self {
        let data = parse_file(filename);

        Solution { data }
    }

    fn get_connected_vars(graph: HashMap<String, Vec<String>>, start: &str) -> HashSet<String> {
        let mut result = HashSet::new();
        let mut todo = vec![start];
        while !todo.is_empty() {
            let e = todo.pop().unwrap();
            for var in graph.get(e).unwrap().iter() {
                if result.contains(var) {
                    continue;
                }
                result.insert(var.to_string());
                todo.push(var);
            }
        }
        result
    }

    fn get_required_vars(&self, s: &str) -> HashSet<String> {
        let mut var_graph: HashMap<String, Vec<String>> = HashMap::new();

        self.data.iter().for_each(|s| {
            let (v, rest) = s.split_once(" ").unwrap();
            var_graph.entry(v.to_string()).or_insert(Vec::new());
            if rest.contains("at") {
            } else if rest.contains("from") {
                let rest: Vec<_> = rest.split(" ").collect();
                let other = rest[3];
                var_graph
                    .entry(v.to_string())
                    .and_modify(|n| n.push(other.to_string()))
                    .or_insert(vec![other.to_string()]);
                var_graph
                    .entry(other.to_string())
                    .and_modify(|n| n.push(v.to_string()))
                    .or_insert(vec![v.to_string()]);
            } else if rest.contains("between") {
                let rest: Vec<_> = rest.split(" ").collect();
                let other = rest[2];
                let another = rest[4];
                var_graph
                    .entry(v.to_string())
                    .and_modify(|n| {
                        n.push(other.to_string());
                        n.push(another.to_string());
                    })
                    .or_insert(vec![other.to_string(), another.to_string()]);
                var_graph
                    .entry(other.to_string())
                    .and_modify(|n| {
                        n.push(v.to_string());
                        n.push(another.to_string());
                    })
                    .or_insert(vec![v.to_string(), another.to_string()]);
                var_graph
                    .entry(another.to_string())
                    .and_modify(|n| {
                        n.push(other.to_string());
                        n.push(v.to_string());
                    })
                    .or_insert(vec![other.to_string(), v.to_string()]);
            }
        });

        Self::get_connected_vars(var_graph, s)
    }

    fn solve_for(&self, s: &str) -> (i64, i64) {
        let mut problem = Problem::new(OptimizationDirection::Minimize); // direction should not matter, there is only one solution

        let required_vars: HashSet<String> = self.get_required_vars(s);

        // dbg!(&required_vars);

        let vars: HashMap<String, (Variable, Variable)> = required_vars
            .clone()
            .into_iter()
            .map(|s| {
                let x = problem.add_var(1.0, (-1000000.0 as f64, i32::MAX as f64));
                let y = problem.add_var(1.0, (-1000000.0 as f64, i32::MAX as f64));
                (s, (x, y))
            })
            .collect();

        // dbg!(&vars);
        assert_eq!(required_vars.len(), vars.len());

        self.data.iter().for_each(|s| {
            let (v, rest) = s.split_once(" ").unwrap();
            if !required_vars.contains(v) {
                return;
            }
            if rest.contains("at") {
                let rest: Vec<_> = rest.split(" ").collect();
                let (x, y) = rest[2].split_once(",").unwrap();
                problem.add_constraint(
                    &[(vars.get(v).unwrap().0, 1.0)],
                    ComparisonOp::Eq,
                    x.parse::<i32>().unwrap() as f64,
                );
                problem.add_constraint(
                    &[(vars.get(v).unwrap().1, 1.0)],
                    ComparisonOp::Eq,
                    y.parse::<i32>().unwrap() as f64,
                );
            } else if rest.contains("from") {
                let rest: Vec<_> = rest.split(" ").collect();
                let other = rest[3];
                let (dx, dy) = rest[1].split_once(",").unwrap();
                problem.add_constraint(
                    &[
                        (vars.get(other).unwrap().0, -1.0),
                        (vars.get(v).unwrap().0, 1.0),
                    ],
                    ComparisonOp::Eq,
                    dx.parse::<i32>().unwrap() as f64,
                );
                problem.add_constraint(
                    &[
                        (vars.get(other).unwrap().1, -1.0),
                        (vars.get(v).unwrap().1, 1.0),
                    ],
                    ComparisonOp::Eq,
                    dy.parse::<i32>().unwrap() as f64,
                );
            } else if rest.contains("between") {
                let rest: Vec<_> = rest.split(" ").collect();
                let other = rest[2];
                let another = rest[4];
                problem.add_constraint(
                    &[
                        (vars.get(other).unwrap().0, 0.5),
                        (vars.get(another).unwrap().0, 0.5),
                        (vars.get(v).unwrap().0, -1.0),
                    ],
                    ComparisonOp::Eq,
                    0.0,
                );
                problem.add_constraint(
                    &[
                        (vars.get(other).unwrap().1, 0.5),
                        (vars.get(another).unwrap().1, 0.5),
                        (vars.get(v).unwrap().1, -1.0),
                    ],
                    ComparisonOp::Eq,
                    0.0,
                );
            }
        });

        let solution = problem.solve().unwrap().into_solution().unwrap();
        let x = solution.var_value(vars.get(s).unwrap().0);
        let y = solution.var_value(vars.get(s).unwrap().1);
        (x as i64, y as i64)
    }

    fn part_one(&self) -> (i64, i64) {
        self.solve_for("SHOVEL")
    }

    fn part_two(&mut self) -> (i64, i64) {
        self.solve_for("X")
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
        const EXPECTED: (i64, i64) = (10185, 13797);

        let solution = Solution::new(FILENAME);
        let result = solution.part_one();

        assert!(
            EXPECTED == result,
            "expected {:?} but got {:?}",
            EXPECTED,
            result
        );
    }

    #[test]
    fn test_example1_part_one() {
        const FILENAME: &str = "example1.txt";
        const EXPECTED: (i64, i64) = (3, 3);

        let solution = Solution::new(FILENAME);
        let result = solution.part_one();

        assert!(
            EXPECTED == result,
            "expected {:?} but got {:?}",
            EXPECTED,
            result
        );
    }
}
