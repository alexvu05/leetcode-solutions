use std::collections::HashMap;

impl Solution {
    // Time: O(total length of strings) | Space: O(n)
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut count: HashMap<&str, i32> = HashMap::new();
        for s in &arr {
            *count.entry(s.as_str()).or_insert(0) += 1;
        }

        let mut k = k;
        for s in &arr {                              // original order decides "kth"
            if count[s.as_str()] == 1 {
                k -= 1;
                if k == 0 {
                    return s.clone();
                }
            }
        }
        String::new()                                // fewer than k distinct strings
    }
}