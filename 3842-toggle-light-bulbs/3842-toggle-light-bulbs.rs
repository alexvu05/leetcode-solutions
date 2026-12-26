impl Solution {
    // Time: O(n + 100) | Space: O(100) = O(1)
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut on = [false; 101];               // on[b] = bulb b is currently lit

        for &b in &bulbs {
            on[b as usize] ^= true;              // flip the bulb
        }

        // Scanning indices in order gives the answer already sorted ascending
        (1..=100).filter(|&b| on[b as usize]).collect()
    }
}