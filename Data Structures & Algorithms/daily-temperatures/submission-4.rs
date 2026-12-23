impl Solution {
    pub fn daily_temperatures(temperatures: Vec<i32>) -> Vec<i32> {
        let mut res: Vec<i32> = vec![0; temperatures.len()];
        let mut stack: Vec<(usize, i32)> = Vec::new();

        for (idx, &t) in temperatures.iter().enumerate() {
            loop {
                if let Some((i, prev)) = stack.last() && prev < &t {
                    let Some((i, prev)) = stack.pop() else { unreachable!() };
                    res[i] = idx as i32 - i as i32;
                } else {
                    break;
                }
            }
            stack.push((idx, t));
        }

        res
    }
}
