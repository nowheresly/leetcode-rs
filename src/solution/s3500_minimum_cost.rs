pub struct Solution {}

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();

        let mut prefix_nums = vec![0i64; n + 1];
        let mut prefix_cost = vec![0i64; n + 1];

        for i in 0..n {
            prefix_nums[i + 1] = prefix_nums[i] + nums[i] as i64;
            prefix_cost[i + 1] = prefix_cost[i] + cost[i] as i64;
        }

        let mut dp = vec![0i64; n + 1];
        dp[n] = 0;

        for l in (0..n).rev() {
            let mut min_cost = i64::MAX;
            let suffix_cost_penalty = k as i64 * (prefix_cost[n] - prefix_cost[l]);

            for r in l..n {
                let subarray_base_cost = prefix_nums[r + 1] * (prefix_cost[r + 1] - prefix_cost[l]);

                let total = subarray_base_cost + suffix_cost_penalty + dp[r + 1];

                if total < min_cost {
                    min_cost = total;
                }
            }
            dp[l] = min_cost;
        }
        dp[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums: Vec<i32> = vec![3, 1, 4];
        let cost: Vec<i32> = vec![4, 6, 6];
        let k: i32 = 1;
        assert_eq!(110, Solution::minimum_cost(nums, cost, k));
    }
}
