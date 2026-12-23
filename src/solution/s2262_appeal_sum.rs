
pub struct Solution {}

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut last = vec![-1; 26];
        let mut ans:i64 = 0;
        let s = s.as_bytes();
        let n = s.len();
        for i in 0..n {
            let c = s[i] - 'a' as u8;
            ans += (i as i64 - last[c as usize]) * (n as i64 - i as i64);
            last[c as usize] = i as i64;
        }
        ans
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let s: String = "abbca".to_string();
        assert_eq!(28, Solution::appeal_sum(s));
    }
}
