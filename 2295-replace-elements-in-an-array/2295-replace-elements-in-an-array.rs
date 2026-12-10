use std::collections::HashMap;

impl Solution {
    // Time: O(n + m) | Space: O(n)
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        // value -> current index
        let mut pos: HashMap<i32, usize> =
            nums.iter().enumerate().map(|(i, &x)| (x, i)).collect();

        for op in &operations {
            let (a, b) = (op[0], op[1]);
            let i = pos.remove(&a).unwrap();   // `a` is guaranteed to be present
            nums[i] = b;                       // overwrite in place
            pos.insert(b, i);                  // `b` now lives where `a` was
        }

        nums
    }
}