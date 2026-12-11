impl Solution {
    // Time: O(n + m) | Space: O(m)
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let (s, t) = (s.as_bytes(), t.as_bytes());
        let (m, n) = (s.len(), t.len());

        // pre[k]: first free index of t after greedily matching s[..k] from the left (n + 1 = impossible)
        let mut pre = vec![n + 1; m + 1];
        pre[0] = 0;
        let mut j = 0;
        for i in 0..m {
            while j < n && t[j] != s[i] {
                j += 1;
            }
            if j == n {
                break;                       // s[i..] cannot be matched; pre stays n + 1
            }
            j += 1;
            pre[i + 1] = j;
        }

        // suf[k]: start index in t of the greedy-from-the-right match of s[k..] (-1 = impossible)
        let mut suf = vec![-1i64; m + 1];
        suf[m] = n as i64;
        let mut j = n as i64;
        for i in (0..m).rev() {
            j -= 1;
            while j >= 0 && t[j as usize] != s[i] {
                j -= 1;
            }
            if j < 0 {
                break;                       // s[..=i] cannot be matched; suf stays -1
            }
            suf[i] = j;
        }

        // Try every position k as the wildcard: prefix and suffix must leave a free slot between them
        for k in 0..m {
            if pre[k] <= n && suf[k + 1] >= 0 && (pre[k] as i64) < suf[k + 1] {
                return true;
            }
        }
        false
    }
}