impl Solution {
    // Time: O(requests * restrictions * α(n)) ~ 10^6 | Space: O(n)
    pub fn friend_requests(
        n: i32,
        restrictions: Vec<Vec<i32>>,
        requests: Vec<Vec<i32>>,
    ) -> Vec<bool> {
        // find root with path compression
        fn find(parent: &mut Vec<usize>, x: usize) -> usize {
            let mut root = x;
            while parent[root] != root {
                root = parent[root];
            }
            let mut cur = x;
            while parent[cur] != root {              // compress the whole path
                let next = parent[cur];
                parent[cur] = root;
                cur = next;
            }
            root
        }

        let n = n as usize;
        let mut parent: Vec<usize> = (0..n).collect();
        let mut result = Vec::with_capacity(requests.len());

        for req in &requests {
            let (u, v) = (req[0] as usize, req[1] as usize);
            let (pu, pv) = (find(&mut parent, u), find(&mut parent, v));

            if pu == pv {                            // already friends (directly or indirectly)
                result.push(true);
                continue;
            }

            // Would merging the components of u and v connect a restricted pair?
            let mut ok = true;
            for r in &restrictions {
                let px = find(&mut parent, r[0] as usize);
                let py = find(&mut parent, r[1] as usize);
                if (px == pu && py == pv) || (px == pv && py == pu) {
                    ok = false;
                    break;
                }
            }

            if ok {
                parent[pu] = pv;                     // accept: merge the two components
            }
            result.push(ok);
        }

        result
    }
}