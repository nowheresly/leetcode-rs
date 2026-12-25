pub struct Solution {}

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        if presses == 0 {
            return 1;
        }
        if n == 1 {
            return 2;
        }
        if n == 2 {
            return if presses == 1 { 3 } else { 4 };
        }

        // For n >= 3
        if presses == 1 {
            return 4;
        }
        if presses == 2 {
            return 7;
        }
        8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let n: i32 = 2;
        let presses: i32 = 1;
        assert_eq!(3, Solution::flip_lights(n, presses));
    }
}
