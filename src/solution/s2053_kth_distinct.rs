use std::collections::{HashMap, HashSet};

pub struct Solution {}

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut k = k;
        let mut map: HashMap<String, i32> = HashMap::new();
        for i in 0..arr.len() {
            let val = map.entry(arr[i].to_string()).or_insert(0);
            *val += 1;
        }

        let mut uniq: HashSet<String> = HashSet::new();
        for e in map.iter() {
            if *e.1 == 1 {
                uniq.insert(e.0.to_string());
            }
        }
        for w in arr.iter() {
            if uniq.contains(w) {
                k -= 1;
                if k == 0 {
                    return w.to_string();
                }
            }
        }

        "".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let arr: Vec<String> = vec![
            "d".to_string(),
            "b".to_string(),
            "c".to_string(),
            "b".to_string(),
            "c".to_string(),
            "a".to_string(),
        ];
        let k: i32 = 2;
        assert_eq!("a".to_string(), Solution::kth_distinct(arr, k));
    }
}
