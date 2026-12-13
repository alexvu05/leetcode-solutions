impl Solution {
    // Time: O(n) | Space: O(n) for the owned byte buffer
    pub fn replace_digits(s: String) -> String {
        let mut b = s.into_bytes();

        // Odd positions hold digits; the letter just before (even index) is never modified
        for i in (1..b.len()).step_by(2) {
            b[i] = b[i - 1] + (b[i] - b'0');
        }

        String::from_utf8(b).unwrap()
    }
}