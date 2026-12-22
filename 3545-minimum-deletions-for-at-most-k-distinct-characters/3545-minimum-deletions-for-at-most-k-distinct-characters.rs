impl Solution {
    // Time: O(n + 26 log 26) | Space: O(1)
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut freq = [0i32; 26];
        for b in s.bytes() {
            freq[(b - b'a') as usize] += 1;
        }

        // Frequencies of the characters that actually occur, smallest first
        let mut counts: Vec<i32> = freq.iter().copied().filter(|&c| c > 0).collect();
        counts.sort_unstable();

        // Remove whole characters, cheapest first, until only k kinds remain
        let remove = counts.len().saturating_sub(k as usize);
        counts[..remove].iter().sum()
    }
}