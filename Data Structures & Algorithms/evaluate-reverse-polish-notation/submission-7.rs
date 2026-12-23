impl Solution {
    pub fn eval_rpn(tokens: Vec<String>) -> i32 {
        let mut stack: Vec<i32> = Vec::new();

        for t in &tokens {
            match t.as_str() {
                "+" | "-" | "*" | "/" => {
                    let op2 = stack.pop().unwrap();
                    let op1 = stack.pop().unwrap();
                    let res = match t.as_str() {
                        "+" => op1 + op2,
                        "-" => op1 - op2,
                        "*" => op1 * op2,
                        "/" => op1 / op2,
                        _ => unreachable!(),
                    };
                    stack.push(res);
                },
                num => stack.push(num.parse().unwrap()),
            }
        }

        stack.pop().unwrap()
    }
}
