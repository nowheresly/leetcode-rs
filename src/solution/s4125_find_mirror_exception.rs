use std::collections::HashSet;
pub struct Solution {}
impl Solution {
    pub fn find_mirror_exception(nums: Vec<i32>) -> i32 {
        let present: HashSet<i32> = nums.iter().copied().collect();

        for &num in &nums {
            let rev = Self::reverse(num);
            if !present.contains(&rev) {
                return num;
            }
        }

        -1
    }

    fn reverse(mut x: i32) -> i32 {
        let mut rev = 0;
        while x > 0 {
            rev = rev * 10 + (x % 10);
            x /= 10;
        }
        rev
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {

        let nums: Vec<i32> = vec![19, 18, 18, 18, 91];
        assert_eq!(18, Solution::find_mirror_exception(nums));
    }
}
