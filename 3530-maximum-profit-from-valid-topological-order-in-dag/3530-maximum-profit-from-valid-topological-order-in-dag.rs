impl Solution {
    // Time: O(2^n * n) | Space: O(2^n)
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;

        // pred[v]: bitmask of nodes that must come before v
        let mut pred = vec![0u32; n];
        for e in &edges {
            pred[e[1] as usize] |= 1u32 << e[0];
        }

        let full = (1usize << n) - 1;
        // dp[mask]: best profit for placing exactly the nodes of `mask` first; -1 = unreachable.
        // Max profit <= 1e5 * (22 * 23 / 2) ~ 2.5e7, so i32 is enough.
        let mut dp = vec![-1i32; full + 1];
        dp[0] = 0;

        for mask in 0..=full {                       // mask | bit > mask, so ascending order is valid
            if dp[mask] < 0 {
                continue;
            }
            let pos = mask.count_ones() as i32 + 1;  // next node goes to this 1-based position

            for v in 0..n {
                if (mask >> v) & 1 == 1 {
                    continue;                        // already placed
                }
                let need = pred[v] as usize;
                if need & mask != need {
                    continue;                        // some predecessor not placed yet
                }
                let next = mask | (1 << v);
                let cand = dp[mask] + score[v] * pos;
                if cand > dp[next] {
                    dp[next] = cand;
                }
            }
        }
        dp[full]
    }
}