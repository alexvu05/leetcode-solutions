impl Solution {
    // Time: O(n) | Space: O(1)
    pub fn second_highest(s: String) -> i32 {
        let (mut first, mut second) = (-1i32, -1i32);

        for b in s.bytes() {
            if b.is_ascii_digit() {
                let d = (b - b'0') as i32;
                if d > first {
                    second = first;          // old maximum becomes the runner-up
                    first = d;
                } else if d < first && d > second {
                    second = d;              // strictly between: a new runner-up
                }
            }
        }
        second
    }
}