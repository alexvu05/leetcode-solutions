use std::collections::HashMap;

impl Solution {
    // Time: O(n) expected | Space: O(n)
    pub fn valid_arrangement(pairs: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();   // u -> list of v
        let mut diff: HashMap<i32, i32> = HashMap::new();       // out_degree - in_degree

        for p in &pairs {
            let (u, v) = (p[0], p[1]);
            adj.entry(u).or_default().push(v);
            *diff.entry(u).or_insert(0) += 1;
            *diff.entry(v).or_insert(0) -= 1;
        }

        // Eulerian path must start at the node with out - in == 1; for a circuit any node works
        let start = diff
            .iter()
            .find(|&(_, &d)| d == 1)
            .map(|(&k, _)| k)
            .unwrap_or(pairs[0][0]);

        // Hierholzer's algorithm (iterative): nodes are emitted in post-order
        let mut stack = vec![start];
        let mut path: Vec<i32> = Vec::with_capacity(pairs.len() + 1);
        while let Some(&u) = stack.last() {
            match adj.get_mut(&u).and_then(|nbrs| nbrs.pop()) {
                Some(v) => stack.push(v),        // follow an unused edge u -> v
                None => {
                    path.push(u);                // dead end: u is finished
                    stack.pop();
                }
            }
        }
        path.reverse();

        // Consecutive nodes of the Euler path are the arranged pairs
        path.windows(2).map(|w| vec![w[0], w[1]]).collect()
    }
}