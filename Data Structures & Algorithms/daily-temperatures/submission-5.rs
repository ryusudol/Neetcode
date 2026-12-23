impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut res = vec![0; temperatures.len()];
        let mut stack: Vec<(usize, i32)> = Vec::new();

        for (i, &t) in temperatures.iter().enumerate() {
            while let Some(&(top_i, top_t)) = stack.last() {
                if t > top_t {
                    stack.pop();
                    res[top_i] = (i - top_i) as i32;
                } else {
                    break;
                }
            }
            stack.push((i, t));
        }

        res
    }
}
