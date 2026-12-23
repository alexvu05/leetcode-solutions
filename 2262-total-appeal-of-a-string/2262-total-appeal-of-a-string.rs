impl Solution {
    // Time: O(n) | Space: O(1)
    pub fn appeal_sum(s: String) -> i64 {
        let n = s.len() as i64;
        let mut last = [-1i64; 26];             // previous index of each letter (-1 = none yet)
        let mut total = 0i64;

        for (i, b) in s.bytes().enumerate() {
            let c = (b - b'a') as usize;
            let i = i as i64;
            // s[i] is the first occurrence of its letter in substrings that start in (last, i]
            // and end in [i, n-1]
            total += (i - last[c]) * (n - i);
            last[c] = i;
        }
        total
    }
}