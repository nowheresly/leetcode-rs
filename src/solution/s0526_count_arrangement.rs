
pub struct Solution {}

impl Solution {
    pub fn count_arrangement(n: i32) -> i32 {
        let mut visited = vec![false;n as usize+1];
        let mut res = 0;
        calculate(n, 1, &mut visited, &mut res);
        res
    }
}

fn calculate(n: i32, pos: i32, visited: &mut [bool], res: &mut i32) {
    if pos > n  {
        *res += 1;
        return;
    }

    for i in 1..=n {
        if visited[i as usize] == false && (pos % i == 0 || i % pos == 0) {
            visited[i as usize] = true;
            calculate(n, pos + 1, visited, res);
            visited[i as usize] = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let n: i32 = 2;
        assert_eq!(2, Solution::count_arrangement(n));

    }
}
