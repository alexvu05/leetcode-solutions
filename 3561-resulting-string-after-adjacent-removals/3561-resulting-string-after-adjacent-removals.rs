impl Solution {
    // Time: O(n) | Space: O(n)
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<u8> = Vec::with_capacity(s.len());

        for &c in s.as_bytes() {
            if let Some(&top) = stack.last() {
                // consecutive in the circular alphabet: difference is 1 or 25 (mod 26)
                let d = (top as i32 - c as i32).rem_euclid(26);
                if d == 1 || d == 25 {
                    stack.pop();                 // remove the pair
                    continue;
                }
            }
            stack.push(c);
        }

        String::from_utf8(stack).unwrap()
    }
}