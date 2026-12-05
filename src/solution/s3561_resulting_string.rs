
pub struct Solution {}

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut st: Vec<u8> = Vec::new();
        for c in s.bytes() {
            if let Some(&last) = st.last() {
                let d = (last as i32 - c as i32).abs();
                if d == 1 || d == 25 {
                    st.pop();
                    continue;
                }
            }
            st.push(c);
        }
        String::from_utf8(st).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let s: String = "abc".to_string();
        assert_eq!("c", Solution::resulting_string(s));

    }
}
