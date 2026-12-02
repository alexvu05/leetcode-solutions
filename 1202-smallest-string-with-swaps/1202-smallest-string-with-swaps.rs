impl Solution {
    // Time: O((n + m) α(n) + n log n) | Space: O(n)
    pub fn smallest_string_with_swaps(s: String, pairs: Vec<Vec<i32>>) -> String {
        // find root with path compression
        fn find(parent: &mut Vec<usize>, x: usize) -> usize {
            let mut root = x;
            while parent[root] != root {
                root = parent[root];
            }
            let mut cur = x;
            while parent[cur] != root {
                let next = parent[cur];
                parent[cur] = root;
                cur = next;
            }
            root
        }

        let bytes = s.as_bytes();
        let n = bytes.len();
        let mut parent: Vec<usize> = (0..n).collect();

        // Union every pair of swappable indices
        for p in &pairs {
            let a = find(&mut parent, p[0] as usize);
            let b = find(&mut parent, p[1] as usize);
            if a != b {
                parent[a] = b;
            }
        }

        // Group indices by component root; scanning i in order keeps each group sorted
        let mut groups: Vec<Vec<usize>> = vec![Vec::new(); n];
        for i in 0..n {
            let r = find(&mut parent, i);
            groups[r].push(i);
        }

        // In each component: sorted characters go to sorted indices
        let mut result = vec![0u8; n];
        for idx in groups.iter().filter(|g| !g.is_empty()) {
            let mut chars: Vec<u8> = idx.iter().map(|&i| bytes[i]).collect();
            chars.sort_unstable();
            for (&i, &c) in idx.iter().zip(chars.iter()) {
                result[i] = c;
            }
        }

        String::from_utf8(result).unwrap()
    }
}