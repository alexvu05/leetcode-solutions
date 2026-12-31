impl Solution {
    // Time: O(1) | Space: O(1)
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let (a, b) = (edges[0][0], edges[0][1]);
        // The center is the node common to the first two edges
        if a == edges[1][0] || a == edges[1][1] {
            a
        } else {
            b
        }
    }
}