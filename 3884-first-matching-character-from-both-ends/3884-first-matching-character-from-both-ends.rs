impl Solution {
    // Time: O(n) | Space: O(1)
    pub fn first_matching_index(s: String) -> i32 {
        let b = s.as_bytes();
        let n = b.len();

        // Mirrored pairs repeat after the middle, so the first half (plus the center) is enough
        for i in 0..(n + 1) / 2 {
            if b[i] == b[n - 1 - i] {
                return i as i32;      // first match is the smallest index
            }
        }
        -1
    }
}