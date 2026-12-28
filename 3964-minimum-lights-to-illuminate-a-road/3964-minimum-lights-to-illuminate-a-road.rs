impl Solution {
    // Time: O(n) | Space: O(n)
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();

        // Difference array: diff[l] += 1, diff[r + 1] -= 1 for every existing bulb
        let mut diff = vec![0i32; n + 1];
        for (i, &v) in lights.iter().enumerate() {
            if v > 0 {
                let l = i.saturating_sub(v as usize);
                let r = (i + v as usize).min(n - 1);
                diff[l] += 1;
                diff[r + 1] -= 1;
            }
        }

        let (mut ans, mut cover, mut run) = (0, 0, 0);   // run = length of the current dark segment
        for i in 0..n {
            cover += diff[i];
            if cover == 0 {
                run += 1;                                // position i is dark
            } else {
                ans += (run + 2) / 3;                    // close the dark segment: ceil(run / 3) bulbs
                run = 0;
            }
        }
        ans += (run + 2) / 3;                            // a dark segment may end at the last position
        ans
    }
}