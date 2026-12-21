impl Solution {
    // Time: O(n * m * D * 3) with D ~ 2000 | Space: O(n * m * D)
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        let (a, b) = (s1.as_bytes(), s2.as_bytes());
        // memo[(i, j, d + 1000)]: 0 = unknown, 1 = true, 2 = false
        let mut memo = vec![0u8; (a.len() + 1) * (b.len() + 1) * 2001];
        Self::dfs(a, b, 0, 0, 0, &mut memo)
    }

    // d = (original chars represented by s1[..i]) - (original chars represented by s2[..j])
    fn dfs(a: &[u8], b: &[u8], i: usize, j: usize, d: i32, memo: &mut Vec<u8>) -> bool {
        let (n, m) = (a.len(), b.len());
        if i == n && j == m {
            return d == 0;
        }
        if d.abs() > 1000 {
            return false;                        // |d| <= 999 is guaranteed; defensive guard
        }
        let key = (i * (m + 1) + j) * 2001 + (d + 1000) as usize;
        if memo[key] != 0 {
            return memo[key] == 1;
        }

        let res = if i < n && a[i].is_ascii_digit() {
            // s1 starts a number of 1..=3 digits
            let (mut num, mut k, mut ok) = (0i32, i, false);
            while k < n && k < i + 3 && a[k].is_ascii_digit() {
                num = num * 10 + (a[k] - b'0') as i32;
                k += 1;
                if Self::dfs(a, b, k, j, d + num, memo) {
                    ok = true;
                    break;
                }
            }
            ok
        } else if j < m && b[j].is_ascii_digit() {
            // s2 starts a number of 1..=3 digits
            let (mut num, mut k, mut ok) = (0i32, j, false);
            while k < m && k < j + 3 && b[k].is_ascii_digit() {
                num = num * 10 + (b[k] - b'0') as i32;
                k += 1;
                if Self::dfs(a, b, i, k, d - num, memo) {
                    ok = true;
                    break;
                }
            }
            ok
        } else if d == 0 {
            // both sides are plain letters (or finished): they must match exactly
            i < n && j < m && a[i] == b[j] && Self::dfs(a, b, i + 1, j + 1, 0, memo)
        } else if d > 0 {
            // s1 is ahead: s2's letter is absorbed by one of s1's wildcard characters
            j < m && Self::dfs(a, b, i, j + 1, d - 1, memo)
        } else {
            // s2 is ahead: s1's letter is absorbed by one of s2's wildcard characters
            i < n && Self::dfs(a, b, i + 1, j, d + 1, memo)
        };

        memo[key] = if res { 1 } else { 2 };
        res
    }
}