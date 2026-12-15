impl Solution {
    // Time: O(m * n) | Space: O(1) extra (besides the output)
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let (m, n) = (land.len(), land[0].len());
        let mut res = Vec::new();

        for i in 0..m {
            for j in 0..n {
                if land[i][j] != 1 {
                    continue;
                }
                // Top-left corner: no farmland directly above or directly to the left
                if (i > 0 && land[i - 1][j] == 1) || (j > 0 && land[i][j - 1] == 1) {
                    continue;
                }

                // Extend down the column and right along the row to find the bottom-right corner
                let (mut r, mut c) = (i, j);
                while r + 1 < m && land[r + 1][j] == 1 {
                    r += 1;
                }
                while c + 1 < n && land[i][c + 1] == 1 {
                    c += 1;
                }
                res.push(vec![i as i32, j as i32, r as i32, c as i32]);
            }
        }
        res
    }
}