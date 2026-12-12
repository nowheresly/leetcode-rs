pub struct Solution {}

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut mx = 0;
        let mut mx2 = 0;
        for x in nums {
            let v = i64::abs(x as i64);
            if v > mx {
                mx2 = mx;
                mx = v;
            } else if v > mx2 {
                mx2 = v;
            }
        }
        mx * mx2 * 100_000i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let nums: Vec<i32> = vec![-5, 7, 0];
        assert_eq!(3_500_000, Solution::max_product(nums));
    }
}
