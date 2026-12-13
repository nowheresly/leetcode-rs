pub struct Solution {}

impl Solution {
    pub fn replace_digits(s: String) -> String {
        let mut bytes = s.into_bytes();

        for i in (1..bytes.len()).step_by(2) {
            bytes[i] = Self::shift(bytes[i - 1], bytes[i] - b'0');
        }

        String::from_utf8(bytes).unwrap()
    }

    fn shift(c: u8, x: u8) -> u8 {
        c + x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let s: String = "a1c1e1".to_string();
        assert_eq!(String::from("abcdef"), Solution::replace_digits(s));
    }
}
