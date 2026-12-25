use std::collections::HashSet;

impl Solution {
    // Time: O(16 * 6) = O(1) | Space: O(1)
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        let m = n.min(6) as usize;                 // the pattern of the 4 buttons repeats every 6 bulbs
        let mut seen: HashSet<u32> = HashSet::new();

        for mask in 0u32..16 {                     // buttons pressed an odd number of times
            let k = mask.count_ones() as i32;
            // each odd button costs one press; the leftover presses must cancel in pairs
            if k > presses || (presses - k) % 2 != 0 {
                continue;
            }

            let mut state = 0u32;                  // bit i = bulb (i + 1) is flipped
            for i in 0..m {
                let label = i + 1;
                let mut flip = false;
                if mask & 1 != 0 { flip ^= true; }                          // button 1: all bulbs
                if mask & 2 != 0 && label % 2 == 0 { flip ^= true; }        // button 2: even labels
                if mask & 4 != 0 && label % 2 == 1 { flip ^= true; }        // button 3: odd labels
                if mask & 8 != 0 && label % 3 == 1 { flip ^= true; }        // button 4: labels 3k + 1
                if flip {
                    state |= 1 << i;
                }
            }
            seen.insert(state);
        }
        seen.len() as i32
    }
}