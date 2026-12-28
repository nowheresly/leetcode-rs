pub struct Solution {}

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut diff = vec![0; n + 1];

        for i in 0..n as i32 {
            let v = lights[i as usize];
            if v > 0 {
                diff[0.max(i-v) as usize] += 1;
                diff[n.min((i+v+1) as usize)] -= 1;
            }
        }
        diff[n] += 1;

        let mut is_lit = 0;
        let mut len = 0;
        let mut ans = 0;
        for i in 0..=n {
            is_lit += diff[i];

            if is_lit > 0 {
                ans += (len +2) / 3;
                len = 0;
            } else {
                len += 1;
            }
        }
        ans
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let lights: Vec<i32> = vec![0, 0, 0, 2, 0];
        assert_eq!(1, Solution::min_lights(lights));
    }
}
