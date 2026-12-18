impl Solution {
    pub fn product_except_self(nums: Vec<i32>) -> Vec<i32> {
        let mut zero_cnt = 0;
        let mut prod = 1;
        for &num in &nums {
            if num != 0 {
                prod *= num;
            } else {
                zero_cnt += 1;
            }
        }

        if zero_cnt > 1 {
            return vec![0; nums.len()];
        }

        let mut res = vec![0; nums.len()];
        for (i, &num) in nums.iter().enumerate() {
            if zero_cnt == 1 {
                res[i] = if num == 0 { prod } else { 0 };
            } else {
                res[i] = prod / num;
            }
        }

        res
    }
}
