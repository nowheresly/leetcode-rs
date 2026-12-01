
pub struct Solution {}

impl Solution {
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (a, b, c) = (a as i64, b as i64, c as i64);
        // Precompute four LCMs so each evaluation of f(x) takes O(1) time.
        let lab = Self::lcm(a, b);
        let lac = Self::lcm(a, c);
        let lbc = Self::lcm(b, c);
        let labc = Self::lcm(lab, c);

        // Binary search for the smallest x with f(x) >= n, the n-th ugly number.
        let mut lo = 1i64;
        let mut hi = 2000000000i64;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if Self::count_ugly(mid, a, b, c, lab, lac, lbc, labc) >= n as i64 {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
    }

    // Inclusion-exclusion: count the ugly numbers in [1, x].
    fn count_ugly(x: i64, a: i64, b: i64, c: i64, lab: i64, lac: i64, lbc: i64, labc: i64) -> i64 {
        x / a + x / b + x / c - x / lab - x / lac - x / lbc + x / labc
    }

    fn lcm(x: i64, y: i64) -> i64 {
        x / Self::gcd(x, y) * y
    }

    fn gcd(mut x: i64, mut y: i64) -> i64 {
        while y != 0 {
            let temp = y;
            y = x % y;
            x = temp;
        }
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let n: i32 = 3;
        let a: i32 = 2;
        let b: i32 = 3;
        let c: i32 = 5;
        assert_eq!(4, Solution::nth_ugly_number(n,a,b,c));

    }
}
