impl Solution {
    // Time: O(log n) | Space: O(1)
    pub fn bulb_switch(n: i32) -> i32 {
        // Largest r with r * r <= n; done with integers to avoid floating-point error
        let n = n as i64;
        let mut r = (n as f64).sqrt() as i64;       // starting estimate
        while r * r > n {
            r -= 1;
        }
        while (r + 1) * (r + 1) <= n {
            r += 1;
        }
        r as i32
    }
}