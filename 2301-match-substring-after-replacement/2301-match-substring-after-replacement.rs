impl Solution {
    // Time: O(|s| * |sub|) | Space: O(1) (128 x 128 table)
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let s = s.as_bytes();
        let sub = sub.as_bytes();

        // ok[old][new] = true if `old` in sub may be replaced by `new`
        let mut ok = [[false; 128]; 128];
        for m in &mappings {
            ok[m[0] as usize][m[1] as usize] = true;
        }

        // Try every starting position of sub inside s
        for i in 0..=(s.len() - sub.len()) {
            let matched = (0..sub.len()).all(|j| {
                let (a, b) = (s[i + j], sub[j]);
                a == b || ok[b as usize][a as usize]      // same char, or sub[j] may become s[i+j]
            });
            if matched {
                return true;
            }
        }
        false
    }
}