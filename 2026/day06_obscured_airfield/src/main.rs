use std::{collections::{HashMap, HashSet}, fs::File, io::Read, time::Instant};

/// Problem specific data type T should be properly defined as a first step in
/// solving any task.
///
/// Some common types from previous tasks are:
///
/// - Vec\<(i32, i32, ...)\> for independent single line calculations
/// - Vec\<Vec\<char\>\> for 2 dimensional maps
/// - Vec\<SomeStruct\> for more complex logic
///
type T = HashMap<u64, HashSet<u64>>; // TODO: optimize by using a vec instead...

/// Reads contents from a file and parses them into the problem specific data type T.
fn parse_file(filename: &str) -> T {
    let mut file = File::open(filename).unwrap();
    let mut data = String::new();

    file.read_to_string(&mut data).unwrap();

    let data = data.trim_end(); // remove trailing newline. (editor specific problem)

    /* ----- Actual problem starts here ----- */

    let mut map : HashMap<u64, HashSet<u64>> = HashMap::new();

    data.split("\n").for_each(|s| {
        let (lhs, rhs) = s.split_once("-").unwrap();
        let k = lhs.parse::<u64>().unwrap();
        let v : HashSet<u64> = rhs.split(",").map(|id| id.parse::<u64>().unwrap()).collect();
        v.iter().for_each(|id| {
            map.entry(*id).and_modify(|n| {n.insert(k);})
                .or_insert(HashSet::from([k]));
        });
        map.entry(k)
            .and_modify(|n| {
                let n_other = n.clone();
                let x : HashSet<u64> = n_other.union(&v).map(|x| *x).collect();
                *n = x;
            })
            .or_insert(v);
    });

    map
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

    fn remove_ids(map : &mut T, ids: &HashSet<u64>) {
        ids.iter().for_each(|id| {map.remove(id).unwrap();});
        map.clone().into_iter().for_each(|(k, v)| {
            let mut new_v = HashSet::new();
            for id in v {
                if !ids.contains(&id) {
                    new_v.insert(id);
                }
            }
            *map.get_mut(&k).unwrap() = new_v;
        });
    }

    fn part_one(&self) -> u64 {
        let mut map = self.data.clone();
        while map.len() != 1 {   
            let mut remove = HashSet::new();
            map.iter().for_each(|(k, v)| if v.len() < 4 { remove.insert(*k);});
            Self::remove_ids(&mut map, &remove);
        }
        *map.keys().next().unwrap() // should be one single element left!
    }

    // returns a vector of values containing north, east, south, west neighbors
    fn get_neighbors<U>(point : (usize, usize), map : &Vec<Vec<U>>) -> Vec<&U> {
        let mut result = Vec::new();
        let size = map.len();
        if point.0 > 0 {
            result.push(&map[point.1][point.0 - 1]);
        }
        if point.0 < size - 1 {
            result.push(&map[point.1][point.0 + 1]);
        }
        if point.1 > 0 {
            result.push(&map[point.1 - 1][point.0]);
        }
        if point.1 < size - 1 {
            result.push(&map[point.1 + 1][point.0]);
        }
        result
    }

    fn construct_nmap(&self) -> Vec<Vec<u64>> {
        let size = self.data.keys().count().isqrt() as usize; // ERIC WASTL IS EVIL!!!
        let mut nmap : Vec<Vec<u64>>= vec![vec![0; size]; size];
        let mut stored = HashSet::new();

        let start = self.data.iter().filter(|(_, v)|v.len() == 2).next().unwrap().0;
        let next = self.data.get(start).unwrap().iter().next().unwrap();
        nmap[0][0] = *start;
        nmap[0][1] = *next;

        stored.insert(*start);
        stored.insert(*next);

        while nmap.clone().iter().flatten().find(|id| **id == 0).is_some() {
            // stores the neighbor ids of each point in nmap
            let neighbor_map : Vec<Vec<HashSet<u64>>>= nmap.clone().into_iter().map(|v| v.into_iter().map(|id| {
                if id == 0 {
                    HashSet::new()
                } else {
                let res = self.data.get(&id).unwrap().clone();
                // already stored neighbors get removed.
                let res : HashSet<u64> = res.into_iter().filter(|id| !stored.contains(id)).collect();
                res
                }
            }).collect::<Vec<HashSet<u64>>>())
            .collect();
            // println!("{:?}", &nmap);    
            'outer : for y in 0..size {
                for x in 0..size {
                    // aleady filled in
                    if nmap[y][x] != 0 {
                        continue;
                    }
                    // skip no neighbors for performance
                    if Self::get_neighbors((x, y), &nmap).iter().all(|&id| *id == 0) {
                        continue;
                    }
                    // TODO: parsing optional may need to panic here!
                    let Some(candidates) : Option<HashSet<u64>> =
                        Self::get_neighbors((x, y), &neighbor_map)
                            .into_iter()
                            .filter(|s| !s.is_empty())
                            .map(|x| x.clone())
                            .reduce(|acc, n| {
                                let res : HashSet<u64> = (acc).intersection(&n).map(|x| *x).collect();
                                res
                            }) else {
                        continue;
                    };
                    // dbg!(&candidates);
                    if candidates.len() == 0 {
                        // dbg!((x, y), &nmap, &neighbor_map, &candidates, &stored);
                        continue;
                    }
                    if candidates.len() == 1 {
                        let item = *candidates.iter().next().unwrap();
                        stored.insert(item);
                        nmap[y][x] = item;
                        continue 'outer; //TODO: why?? fix this maybe performance problem...
                    }
                }  
            }
        }
        
        nmap
    }

    fn find_id(id : u64, map : &Vec<Vec<u64>>) -> (u64, u64) {
        for y in 0..map.len() {
            for x in 0..map.len() {
                if map[y][x] == id {
                    return (x as u64, y as u64);
                }
            }
        }
        panic!("value not in map");
    }

    // rotates the map 90 degrees to the right
    fn rrotate_map(map : &mut Vec<Vec<u64>>) {
        let mut res = vec![vec![]; map.len()];

        // transpose
        for y in 0..map.len() {
            for x in 0..map.len() {
                res[x].push(map[y][x]);
            }
        }
        // reverse rows
        for i in 0..res.len() {
            res[i].reverse();
        }
        
        *map = res;
    }

    fn vflip_map(map : &mut Vec<Vec<u64>>) {
        let mut res = vec![vec![]; map.len()];

        for y in 0..map.len() {
            for x in 0..map.len() {
                res[x].push(map[x][y]);
            }
        }
        // reverse rows
        for i in 0..res.len() {
            res[i].reverse();
        }
        
        *map = res;
    }


    fn part_two(&self, id: u64, id1_pos : (u64, u64), id2_pos : (u64, u64), id3_pos : (u64, u64)) -> (u64, u64) {
        // 1) turn point map into 2d array with normalized distances
        let mut nmap = self.construct_nmap(); //this takes 2 seconds!!!
        // println!("{:?}", nmap);
        Self::rrotate_map(&mut nmap);
        // println!("{:?}", nmap);

        // 2) correctly rotate/flip said array
        let nid1_pos = Self::find_id(1, &nmap);
        let nid2_pos = Self::find_id(2, &nmap);
        let nid3_pos = Self::find_id(3, &nmap);

        while nid1_pos.0.cmp(&nid2_pos.0) != id1_pos.0.cmp(&id2_pos.0)
            && nid1_pos.1.cmp(&nid2_pos.1) != id1_pos.1.cmp(&id2_pos.1) {
            Self::rrotate_map(&mut nmap);
        }

        if nid1_pos.0.cmp(&nid3_pos.0) != id1_pos.0.cmp(&id3_pos.0)
            && nid1_pos.1.cmp(&nid3_pos.1) != id1_pos.1.cmp(&id3_pos.1)  {
            println!("flipping!");
            Self::vflip_map(&mut nmap);
            while nid1_pos.0.cmp(&nid2_pos.0) != id1_pos.0.cmp(&id2_pos.0)
                && nid1_pos.1.cmp(&nid2_pos.1) != id1_pos.1.cmp(&id2_pos.1) {
                Self::rrotate_map(&mut nmap);
            }
        }
        // 3) find position of id 2026 in this array and calculate
        // its non-normalized coordinates.
        let mut nid = Self::find_id(id, &nmap);
        nid.0 += id1_pos.0 - nid1_pos.0;
        nid.1 += id1_pos.1 - nid1_pos.1;
        nid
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
    let result = sol.part_two(2026, (47, 30), (29, 59), (56, 35));
    println!("result two:\t{:?}\tin {:?}", result, before.elapsed());
}

/* -------------------------------------------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_part_one() {
        const FILENAME: &str = "example.txt";
        const EXPECTED: u64 = 6;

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
        const EXPECTED: (u64, u64) = (12, 22); // TODO: transfer solution from problem stmt

        let solution = Solution::new(FILENAME);
        let result = solution.part_two(7, (11, 20), (10, 22), (12, 20));

        assert!(
            EXPECTED == result,
            "expected {:?} but got {:?}",
            EXPECTED,
            result
        );
    }
}
