impl Solution {
    // Time: O(n) | Space: O(n)
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let a: Vec<i64> = nums.iter().map(|&x| x as i64).collect();
        let neg: Vec<i64> = a.iter().map(|&x| -x).collect();
        // sum(max) - sum(min), and min(x) = -max(-x)
        Self::sum_max(&a) + Self::sum_max(&neg)
    }

    // Sum of maximums over all subarrays, via a strictly decreasing monotonic stack
    fn sum_max(a: &[i64]) -> i64 {
        let n = a.len();
        let mut stack: Vec<usize> = Vec::new();
        let mut total = 0i64;

        for i in 0..=n {                                  // i == n acts as a sentinel flushing the stack
            while let Some(&top) = stack.last() {
                if i < n && a[top] > a[i] {
                    break;                                // keep the stack strictly decreasing
                }
                stack.pop();                              // a[i] >= a[top] (or sentinel): R = i
                let left = stack.last().map_or(-1i64, |&l| l as i64);   // L = previous strictly greater
                total += a[top] * (top as i64 - left) * (i as i64 - top as i64);
            }
            if i < n {
                stack.push(i);
            }
        }
        total
    }
}