// The API isBadVersion is defined for you.
// isBadVersion(version: i32) -> bool;
// to call it use self.isBadVersion(version)

impl Solution {
    // Time: O(log n) | Space: O(1)
    pub fn first_bad_version(&self, n: i32) -> i32 {
        let (mut lo, mut hi) = (1i32, n);

        while lo < hi {
            let mid = lo + (hi - lo) / 2;        // avoids overflow of lo + hi when n is near i32::MAX
            if self.isBadVersion(mid) {
                hi = mid;                        // mid itself may be the first bad version
            } else {
                lo = mid + 1;                    // everything up to mid is good
            }
        }
        lo                                       // lo == hi: the first bad version
    }
}