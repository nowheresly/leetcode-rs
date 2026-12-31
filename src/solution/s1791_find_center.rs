use std::collections::HashMap;

pub struct Solution {}

impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let mut map = HashMap::new();
        for edge in edges.iter() {
            let (x, y) = (edge[0], edge[1]);
            *map.entry(x).or_insert(0) += 1;
            *map.entry(y).or_insert(0) += 1;
        }
        for (k, v) in map {
            if v == edges.len() {
                return k;
            }
        }
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let edges: Vec<Vec<i32>> = vec![vec![1, 2], vec![2, 3], vec![4, 2]];
        assert_eq!(2, Solution::find_center(edges));
    }
}
