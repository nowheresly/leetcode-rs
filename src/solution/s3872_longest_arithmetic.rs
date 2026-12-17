pub struct Solution {}

impl Solution {
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n <= 3 {
            return n as i32;
        }

        let mut left = vec![0; n];
        let mut right = vec![0; n];

        left[0] = 1;
        left[1] = 2;
        for i in 2..n {
            if nums[i] - nums[i - 1] == nums[i - 1] - nums[i - 2] {
                left[i] = left[i - 1] + 1;
            } else {
                left[i] = 2;
            }
        }

        right[n - 1] = 1;
        right[n - 2] = 2;
        for i in (0..(n - 2)).rev() {
            if nums[i + 1] - nums[i] == nums[i + 2] - nums[i + 1] {
                right[i] = right[i + 1] + 1;
            } else {
                right[i] = 2;
            }
        }

        let mut max_len = 0;

        for i in 0..n {
            max_len = max_len.max((n as i32).min(left[i] + 1));
        }

        for i in 1..(n - 1) {
            let gap = nums[i + 1] - nums[i - 1];

            if gap % 2 != 0 {
                continue;
            }

            let d = gap / 2;

            let mut left_len = 1;
            if i as i32 - 2 >= 0 && nums[i - 1] - nums[i - 2] == d {
                left_len = left[i - 1];
            }

            let mut right_len = 1;
            if i + 2 < n && nums[i + 2] - nums[i + 1] == d {
                right_len = right[i + 1];
            }

            max_len = max_len.max(left_len + 1 + right_len);
        }
        max_len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums: Vec<i32> = vec![9, 7, 5, 10, 1];
        assert_eq!(5, Solution::longest_arithmetic(nums));
    }
}
