use std::collections::BinaryHeap;
use std::cmp::Reverse;
pub struct Solution {}

#[derive(Clone)]
pub struct Data {
    city: usize,
    cost: i64
}

impl Solution {
    pub fn min_cost(n: i32, roads: Vec<Vec<i32>>, apple_cost: Vec<i32>, k: i32) -> Vec<i64> {
        let n = n as usize;
        let mut graph:Vec<Vec<Data>> = vec![vec![];n as usize];

        for r in roads {
            let city_a = r[0] as usize - 1;
            let city_b = r[1] as usize - 1;
            let cost = r[2] as i64;
            graph[city_a as usize].push(Data {city: city_b, cost});
            graph[city_b as usize].push(Data {city: city_a, cost});
        }

        let mut res = vec![0i64; n as usize];

        for start_city in 0..n {
            res[start_city] = shortest_path(start_city, &graph, &apple_cost, k as i64, n);
        }

        res
    }
}

fn shortest_path(start_city: usize, graph: &Vec<Vec<Data>>, apple_cost:&Vec<i32>, k:i64, n:usize) -> i64 {
    let mut travel_costs = vec![i64::MAX; n];
    travel_costs[start_city] = 0;

    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0i64, start_city)));
    let mut min_cost = i64::MAX;

    while let Some(Reverse((travel_cost, city))) = pq.pop() {

        min_cost = min_cost.min(apple_cost[city as usize] as i64 + (k+1) * travel_cost);

        for next in &graph[city] {
            let next_cost = travel_cost + next.cost;
            if next_cost < travel_costs[next.city] {
                travel_costs[next.city] = next_cost;
                pq.push(Reverse((next_cost, next.city)));
            }
        }
    }

    min_cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let n: i32 = 4;
        let roads: Vec<Vec<i32>> = vec![vec![1, 2, 4], vec![2, 3, 2], vec![2, 4, 5], vec![3, 4, 1], vec![1, 3, 4]];
        let apple_cost: Vec<i32> = vec![56, 42, 102, 301];
        let k: i32 = 2;
        assert_eq!(vec![54,42,48,51], Solution::min_cost(n, roads, apple_cost, k));
    }
}
