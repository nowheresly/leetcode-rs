
pub struct Solution {}

impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut rest = s.as_str();
        for w in words {
            match rest.strip_prefix(&w) {
                Some("") => return true,
                Some(remaining) => rest = remaining,
                None => return false,
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let s: String = "iloveleetcode".to_string();
        let words: Vec<String> = vec!["i".to_string(), "love".to_string(), "leetcode".to_string(), "apples".to_string()];
        assert_eq!(true, Solution::is_prefix_string(s, words));
    }
}
