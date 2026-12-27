impl Solution {
    // Time: O(1) | Space: O(1)
    pub fn traffic_signal(timer: i32) -> String {
        match timer {
            0 => "Green",
            30 => "Orange",
            31..=90 => "Red",        // 30 < timer <= 90 for integers
            _ => "Invalid",
        }
        .to_string()
    }
}