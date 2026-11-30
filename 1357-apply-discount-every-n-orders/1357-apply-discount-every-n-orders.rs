use std::collections::HashMap;

struct Cashier {
    n: i32,
    discount: i32,
    price: HashMap<i32, i32>,   // product id -> price
    count: i32,                 // customers served so far
}

impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let price = products.into_iter().zip(prices.into_iter()).collect();
        Cashier { n, discount, price, count: 0 }
    }

    // &mut self: this method mutates `count`
    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        self.count += 1;

        // Sum in i64 to be safe, convert to f64 only at the end
        let subtotal: i64 = product
            .iter()
            .zip(amount.iter())
            .map(|(p, &a)| self.price[p] as i64 * a as i64)
            .sum();

        if self.count % self.n == 0 {
            // Every n-th customer: pay (100 - discount)% of the subtotal
            subtotal as f64 * (100 - self.discount) as f64 / 100.0
        } else {
            subtotal as f64
        }
    }
}