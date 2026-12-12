impl Solution {
    // Time: O(n) | Space: O(1)
    pub fn max_product(nums: Vec<i32>) -> i64 {
        const M: i64 = 100_000;

        // Track the two largest absolute values (a >= b)
        let (mut a, mut b) = (0i64, 0i64);
        for &x in &nums {
            let v = (x as i64).abs();
            if v > a {
                b = a;
                a = v;
            } else if v > b {
                b = v;
            }
        }

        // Replace a third element by ±10^5 so that the sign is positive
        M * a * b
    }
}