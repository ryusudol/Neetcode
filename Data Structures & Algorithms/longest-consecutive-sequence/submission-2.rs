use std::collections::HashSet;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        let mut set: HashSet<i32> = HashSet::new();
        for &num in &nums {
            set.insert(num);
        }

        let mut longest_seq_len = 0;
        for &num in &nums {
            if !set.contains(&(num - 1)) {
                let mut cur = num;
                let mut cur_len = 1;
                while set.contains(&(cur + 1)) {
                    cur += 1;
                    cur_len += 1;
                }
                longest_seq_len = longest_seq_len.max(cur_len);
            }
        }

        longest_seq_len
    }
}
