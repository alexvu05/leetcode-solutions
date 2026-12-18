impl Solution {
    // Time: O(n^2) | Space: O(n)
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let k = k as i64;

        // p[x] = sum of nums[0..x], c[x] = sum of cost[0..x]
        let mut p = vec![0i64; n + 1];
        let mut c = vec![0i64; n + 1];
        for i in 0..n {
            p[i + 1] = p[i] + nums[i] as i64;
            c[i + 1] = c[i] + cost[i] as i64;
        }

        // dp[x] = min cost to divide nums[0..x].
        // The k * i * costSum part is rewritten as k * (cost suffix starting at the subarray's left end),
        // so we no longer need to remember which subarray number we are on.
        let mut dp = vec![i64::MAX; n + 1];
        dp[0] = 0;
        for x in 1..=n {
            for l in 0..x {
                let cand = dp[l] + p[x] * (c[x] - c[l]) + k * (c[n] - c[l]);
                if cand < dp[x] {
                    dp[x] = cand;
                }
            }
        }
        dp[n]
    }
}