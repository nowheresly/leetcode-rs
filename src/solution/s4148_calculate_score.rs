
pub struct Solution {}
impl Solution {
    pub fn calculate_score(word: String, chars: String, limits: Vec<i32>) -> i32 {
        let mut freq = vec![0; 26];

        let word = word.as_bytes();
        for i in 0..word.len() {
            freq[word[i] as usize - ('a' as usize)] += 1;
        }

        let mut score = 0;
        let chars = chars.as_bytes();
        for i in 0..chars.len() {
            let index = chars[i] - ('a' as u8);
            score += freq[index as usize].min(limits[i]);
        }
        score
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {

        let word: String = "aabbc".to_string();
        let chars: String = "abc".to_string();
        let limits: Vec<i32> = vec![2, 1, 3];
        assert_eq!(4, Solution::calculate_score(word, chars, limits));
    }
}
