pub struct Solution {}

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let ch = s.as_bytes();
        let n = s.len();
        for i in 0..=n/2 {
            if ch[i] == ch[n-i-1] {
                return i as i32;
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
        let s: String = "abcacbd".to_string();
        assert_eq!(1, Solution::first_matching_index(s));
    }
}
