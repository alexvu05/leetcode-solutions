use std::collections::VecDeque;

impl Solution {
    // Time: O(n + E) with E = total length of before_items | Space: O(n + E)
    pub fn sort_items(n: i32, m: i32, group: Vec<i32>, before_items: Vec<Vec<i32>>) -> Vec<i32> {
        let n = n as usize;
        let mut m = m as usize;

        // Every ungrouped item gets its own fresh group id
        let mut grp: Vec<usize> = Vec::with_capacity(n);
        for &g in &group {
            if g == -1 {
                grp.push(m);
                m += 1;
            } else {
                grp.push(g as usize);
            }
        }
        // m is now the total number of groups

        let mut item_adj = vec![vec![]; n];
        let mut item_indeg = vec![0usize; n];
        let mut group_adj = vec![vec![]; m];
        let mut group_indeg = vec![0usize; m];

        for i in 0..n {
            for &b in &before_items[i] {
                let b = b as usize;                 // b must come before i
                if grp[b] == grp[i] {
                    item_adj[b].push(i);            // order inside a group
                    item_indeg[i] += 1;
                } else {
                    group_adj[grp[b]].push(grp[i]); // order between groups
                    group_indeg[grp[i]] += 1;
                }
            }
        }

        let item_order = Self::topo(n, &item_adj, &mut item_indeg);
        let group_order = Self::topo(m, &group_adj, &mut group_indeg);
        if item_order.len() < n || group_order.len() < m {
            return vec![];                          // a cycle exists on one of the levels
        }

        // Bucket items by group, keeping the item topological order
        let mut members: Vec<Vec<i32>> = vec![vec![]; m];
        for &it in &item_order {
            members[grp[it]].push(it as i32);
        }

        // Concatenate buckets in group topological order
        let mut res = Vec::with_capacity(n);
        for g in group_order {
            res.extend(members[g].iter());
        }
        res
    }

    // Kahn's algorithm: returns the topological order (shorter than k if there is a cycle)
    fn topo(k: usize, adj: &Vec<Vec<usize>>, indeg: &mut Vec<usize>) -> Vec<usize> {
        let mut queue: VecDeque<usize> = (0..k).filter(|&v| indeg[v] == 0).collect();
        let mut order = Vec::with_capacity(k);
        while let Some(u) = queue.pop_front() {
            order.push(u);
            for &v in &adj[u] {
                indeg[v] -= 1;
                if indeg[v] == 0 {
                    queue.push_back(v);
                }
            }
        }
        order
    }
}