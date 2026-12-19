impl Solution {
    // Time: O(|s|) | Space: O(1)
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        let mut rest = s.as_str();

        for w in &words {
            match rest.strip_prefix(w.as_str()) {
                Some(r) => {
                    rest = r;                    // consume this word
                    if rest.is_empty() {
                        return true;             // the first k words concatenate to exactly s
                    }
                }
                None => return false,            // word doesn't match (or is longer than what's left)
            }
        }
        false                                    // ran out of words but s still has characters
    }
}