pub struct Solution {}

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let n = hamsters.len();
        let ch = hamsters.as_bytes();
        let mut res = 0;
        let mut i = 0;
        while i < n {
            if ch[i] == b'H' {
                if i + 1 < n && ch[i + 1] == b'.' {
                    res += 1;
                    if i + 2 < n && ch[i + 2] == b'H' {
                        i += 3;
                    } else {
                        i += 2;
                    }
                    continue;
                } else if i > 0 && ch[i - 1] == b'.' {
                    res += 1;
                } else {
                    return -1;
                }
            }
            i += 1;
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(-1, Solution::minimum_buckets(String::from(".HHH.")));
    }
}
