pub struct Solution {}

impl Solution {
    pub fn xor_queries(arr: Vec<i32>, queries: Vec<Vec<i32>>) -> Vec<i32> {
        let n = arr.len();
        let mut prefix_xor = vec![0; n + 1];

        for i in 0..n {
            prefix_xor[i + 1] = prefix_xor[i] ^ arr[i];
        }

        let mut res = vec![0; queries.len()];

        for i in 0..queries.len() {
            res[i] =
                prefix_xor[queries[i][1] as usize + 1] ^ prefix_xor[queries[i][0] as usize];
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let arr: Vec<i32> = vec![1, 3, 4, 8];
        let queries: Vec<Vec<i32>> = vec![vec![0, 1], vec![1, 2], vec![0, 3], vec![3, 3]];
        assert_eq!(vec![2, 7, 14, 8], Solution::xor_queries(arr, queries));
    }
}
