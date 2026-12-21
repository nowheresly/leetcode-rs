
pub struct Solution {}
impl Solution {
    pub fn extremum_ratio_sum(nums: Vec<i32>) -> f64 {
        let mut res = 0.0f64;
        let n = nums.len();
        for i in 0..n {
            let mut max_val = nums[i];
            let mut min_val = nums[i];
            for j in i..n {
                max_val = max_val.max(nums[j]);
                min_val = min_val.min(nums[j]);
                res += max_val as f64 / min_val as f64;
            }
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {

        let nums: Vec<i32> = vec![1, 3, 2];
        assert_eq!(10.50000, Solution::extremum_ratio_sum(nums));
    }
}
