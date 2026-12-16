impl Solution {
    // Time: O(n) | Space: O(n)
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();

        // left[i]: longest non-decreasing run ending at i ; right[i]: starting at i
        let mut left = vec![1usize; n];
        let mut right = vec![1usize; n];
        for i in 1..n {
            if nums[i - 1] <= nums[i] {
                left[i] = left[i - 1] + 1;
            }
        }
        for i in (0..n - 1).rev() {
            if nums[i] <= nums[i + 1] {
                right[i] = right[i + 1] + 1;
            }
        }

        let mut best = *left.iter().max().unwrap();      // no replacement needed

        for i in 0..n {
            if i > 0 {
                best = best.max(left[i - 1] + 1);        // set nums[i] = nums[i-1]
            }
            if i + 1 < n {
                best = best.max(right[i + 1] + 1);       // set nums[i] = nums[i+1]
            }
            if i > 0 && i + 1 < n && nums[i - 1] <= nums[i + 1] {
                best = best.max(left[i - 1] + 1 + right[i + 1]);   // bridge both runs
            }
        }

        best as i32
    }
}