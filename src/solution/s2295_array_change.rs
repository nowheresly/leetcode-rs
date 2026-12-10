use std::collections::HashMap;

pub struct Solution {}

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let n = nums.len();
        let mut map = HashMap::new();
        for i in 0..n {
            map.insert(nums[i], i);
        }
        for op in operations.iter() {
            let x = op[0];
            let y = op[1];
            let &index = map.get(&x).unwrap();
            nums[index] = y;
            map.remove(&x);
            map.insert(y, index);
        }
        nums
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums: Vec<i32> = vec![1, 2, 4, 6];
        let operations: Vec<Vec<i32>> = vec![vec![1, 3], vec![4, 7], vec![6, 1]];
        assert_eq!(vec![3, 2, 7, 1], Solution::array_change(nums, operations));
    }
}
