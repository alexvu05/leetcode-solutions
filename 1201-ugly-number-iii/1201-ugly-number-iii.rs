impl Solution {
    // Time: O(log(2e9)) ~ 31 iterations | Space: O(1)
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        fn gcd(a: i64, b: i64) -> i64 {
            if b == 0 { a } else { gcd(b, a % b) }
        }
        fn lcm(a: i64, b: i64) -> i64 {
            a / gcd(a, b) * b                   // divide first to avoid overflow
        }

        let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);
        let ab = lcm(a, b);
        let ac = lcm(a, c);
        let bc = lcm(b, c);
        let abc = lcm(ab, c);                   // <= a*b*c <= 1e18, fits in i64

        // Number of ugly numbers in [1, x] by inclusion-exclusion
        let count = |x: i64| x / a + x / b + x / c - x / ab - x / ac - x / bc + x / abc;

        // Smallest x with count(x) >= n
        let (mut lo, mut hi) = (1i64, 2_000_000_000i64);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if count(mid) >= n {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo as i32
    }
}