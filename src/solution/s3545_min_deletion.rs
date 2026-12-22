pub struct Solution {}

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let ch = s.as_bytes();
        let mut count = vec![0;26];
        for c in ch {
            count[*c as usize  - 'a' as usize] += 1;
        }
        count.sort();
        let mut index = 0;
        while count[index] == 0 {
            index += 1;
        }
        let mut res = 0;
        while index < 26 && 26 - index > k as usize {
            res += count[index];
            index += 1;
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let s: String = "yyyzz".to_string();
        let k: i32 = 1;
        assert_eq!(2, Solution::min_deletion(s, k));
    }
}
