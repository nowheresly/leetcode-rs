use std::collections::HashMap;

struct Cashier {
    map: HashMap<i32, i32>,
    discount: i32,
    n: i32,
    custom_id: i32,
}

impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let map = products.into_iter().zip(prices).collect();
        Self {
            map,
            discount,
            n,
            custom_id: 0,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        self.custom_id += 1;
        let mut payment = 0.0;

        for (prod, amt) in product.iter().zip(amount.iter()) {
            if let Some(&price) = self.map.get(prod) {
                payment += (price * amt) as f64;
            }
        }

        if self.custom_id % self.n == 0 {
            payment -= (payment * self.discount as f64) / 100.0;
        }

        payment
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let n = 3;
        let discount = 50;
        let products = vec![1, 2, 3, 4, 5, 6, 7];
        let prices = vec![100, 200, 300, 400, 500, 600, 700];

        let mut obj = Cashier::new(n, discount, products, prices);
        let ret_1: f64 = obj.get_bill(vec![1, 2], vec![1, 2]);
        assert!((ret_1 - 500.0).abs() < 1e-9);
    }
}