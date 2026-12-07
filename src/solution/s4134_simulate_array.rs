
pub struct Solution {}
impl Solution {
    pub fn simulate_array(mut nums: Vec<i32>, mut k: i32) -> Vec<i32> {
        let n = nums.len();
        let mut updated = nums.clone();

        while k > 0 {
            k -= 1;

            for i in 0..n {
                if i > 0 && nums[i] > nums[i - 1] {
                    updated[i] += 1;
                }
                if i < n - 1 && nums[i] <= nums[i + 1] {
                    updated[i] -= 1;
                }
            }

            nums.clone_from(&updated);
        }

        updated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {

        let nums: Vec<i32> = vec![3, 1, 2, 4, 2];
        let k: i32 = 1;
        assert_eq!( vec![3,0,2,5,2], Solution::simulate_array(nums, k));
    }
}
