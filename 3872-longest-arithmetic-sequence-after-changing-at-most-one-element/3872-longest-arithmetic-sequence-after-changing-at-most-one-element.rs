impl Solution {
    // Time: O(n) | Space: O(n)
    pub fn longest_arithmetic(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n <= 2 {
            return n as i32;                     // any 1 or 2 elements are arithmetic
        }
        let a: Vec<i64> = nums.iter().map(|&x| x as i64).collect();

        // f[i]: longest arithmetic subarray ending at i ; g[i]: starting at i
        let mut f = vec![1usize; n];
        let mut g = vec![1usize; n];
        f[1] = 2;
        for i in 2..n {
            f[i] = if a[i] - a[i - 1] == a[i - 1] - a[i - 2] { f[i - 1] + 1 } else { 2 };
        }
        g[n - 2] = 2;
        for i in (0..n - 2).rev() {
            g[i] = if a[i + 1] - a[i] == a[i + 2] - a[i + 1] { g[i + 1] + 1 } else { 2 };
        }

        let mut best = 3usize;                                   // 3 consecutive elements can always be fixed
        best = best.max(*f.iter().max().unwrap());               // no replacement

        for p in 0..n {
            if p >= 1 {
                best = best.max(f[p - 1] + 1);                   // p extends the left run
            }
            if p + 1 < n {
                best = best.max(g[p + 1] + 1);                   // p extends the right run
            }
            if p == 0 || p == n - 1 {
                continue;                                        // bridging needs both neighbours
            }

            let gap = a[p + 1] - a[p - 1];                       // must equal 2 * D for p to fit in between

            // Common difference taken from the left run
            if f[p - 1] >= 2 {
                let d = a[p - 1] - a[p - 2];
                if gap == 2 * d {
                    let r = if g[p + 1] >= 2 && a[p + 2] - a[p + 1] == d { g[p + 1] } else { 1 };
                    best = best.max(f[p - 1] + 1 + r);
                }
            }
            // Common difference taken from the right run
            if g[p + 1] >= 2 {
                let d = a[p + 2] - a[p + 1];
                if gap == 2 * d {
                    let l = if f[p - 1] >= 2 && a[p - 1] - a[p - 2] == d { f[p - 1] } else { 1 };
                    best = best.max(l + 1 + g[p + 1]);
                }
            }
        }
        best as i32
    }
}