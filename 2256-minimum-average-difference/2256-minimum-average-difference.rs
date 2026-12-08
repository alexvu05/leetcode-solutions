impl Solution {
    // Time: O(n) | Space: O(1)
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let total: i64 = nums.iter().map(|&x| x as i64).sum();   // sums reach ~1e10 → i64

        let mut prefix = 0i64;
        let mut best = i64::MAX;
        let mut ans = 0usize;

        for i in 0..n {
            prefix += nums[i] as i64;

            let left_cnt = (i + 1) as i64;
            let right_cnt = (n - i - 1) as i64;

            let left_avg = prefix / left_cnt;                      // integer division floors
            let right_avg = if right_cnt == 0 { 0 } else { (total - prefix) / right_cnt };

            let diff = (left_avg - right_avg).abs();
            if diff < best {                                       // strict: keep the smallest index on ties
                best = diff;
                ans = i;
            }
        }
        ans as i32
    }
}