struct MinStack {
    stack: Vec<i32>,
    min_vals: Vec<i32>,
}

impl MinStack {
    pub fn new() -> Self {
        MinStack {
            stack: Vec::new(),
            min_vals: Vec::new(),
        }
    }

    pub fn push(&mut self, val: i32) {
        self.stack.push(val);
        let min_val = if let Some(&cur_min) = self.min_vals.last() {
            val.min(cur_min)
        } else {
            val
        };
        self.min_vals.push(min_val);
    }

    pub fn pop(&mut self) {
        self.stack.pop();
        self.min_vals.pop();
    }

    pub fn top(&self) -> i32 {
        // self.stack[self.stack.len() - 1]
        *self.stack.last().unwrap()
    }

    pub fn get_min(&self) -> i32 {
        // self.min_vals[self.min_vals.len() - 1]
        *self.min_vals.last().unwrap()
    }
}
