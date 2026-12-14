pub struct Solution {}

impl Solution {
    pub fn count_pyramids(grid: Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();
        let mut f = vec![vec![0; n]; m];
        let mut ans = 0;

        for i in (0..m).rev() {
            for j in 0..n {
                if grid[i][j] == 0 {
                    f[i][j] = -1;
                } else if i == m - 1 || j == 0 || j == n - 1 {
                    f[i][j] = 0;
                } else {
                    f[i][j] = f[i + 1][j - 1].min(f[i + 1][j]).min(f[i + 1][j + 1]) + 1;
                    ans += f[i][j];
                }
            }
        }

        for i in 0..m {
            for j in 0..n {
                if grid[i][j] == 0 {
                    f[i][j] = -1;
                } else if i == 0 || j == 0 || j == n-1 {
                    f[i][j] = 0;
                } else {
                    f[i][j] = f[i - 1][j - 1].min(f[i - 1][j]).min(f[i - 1][j + 1]) + 1;
                    ans += f[i][j];
                }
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
        let grid: Vec<Vec<i32>> = vec![vec![0, 1, 1, 0], vec![1, 1, 1, 1]];
        assert_eq!(2, Solution::count_pyramids(grid));
    }
}
