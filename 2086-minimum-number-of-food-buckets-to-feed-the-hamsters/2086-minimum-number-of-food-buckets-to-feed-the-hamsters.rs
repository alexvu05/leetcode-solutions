impl Solution {
    // Time: O(n) | Space: O(n) (mutable copy of the bytes)
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let mut s: Vec<u8> = hamsters.into_bytes();
        let n = s.len();
        let mut count = 0;

        for i in 0..n {
            if s[i] != b'H' {
                continue;
            }
            if i > 0 && s[i - 1] == b'B' {
                continue;                      // already fed by the bucket on its left
            }
            if i + 1 < n && s[i + 1] == b'.' {
                s[i + 1] = b'B';               // prefer the right side: may also feed H at i+2
                count += 1;
            } else if i > 0 && s[i - 1] == b'.' {
                s[i - 1] = b'B';               // fall back to the left side
                count += 1;
            } else {
                return -1;                     // no empty neighbor → hamster cannot be fed
            }
        }
        count
    }
}