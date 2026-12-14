impl Solution {
    // Time: O(m * n) | Space: O(n)
    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        let upright = Self::count(&grid);
        grid.reverse();                          // flip vertically: inverse pyramids become upright
        upright + Self::count(&grid)
    }

    // Counts pyramids whose apex is the topmost cell, using a rolling row of heights
    fn count(grid: &Vec<Vec<i32>>) -> i32 {
        let (m, n) = (grid.len(), grid[0].len());
        let mut below = vec![0i32; n];           // f of the row below
        let mut total = 0;

        for i in (0..m).rev() {
            let mut cur = vec![0i32; n];
            for j in 0..n {
                if grid[i][j] == 0 {
                    continue;                    // barren: f = 0
                }
                if i == m - 1 || j == 0 || j == n - 1 {
                    cur[j] = 1;                  // no room to grow: only the single cell
                } else {
                    cur[j] = 1 + below[j - 1].min(below[j]).min(below[j + 1]);
                    total += cur[j] - 1;         // heights 2..=f are all valid pyramids
                }
            }
            below = cur;
        }
        total
    }
}