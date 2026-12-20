use std::collections::HashSet;

impl Solution {
    pub fn is_valid_sudoku(board: Vec<Vec<char>>) -> bool {
        // check rows
        for row in &board {
            let mut vals: HashSet<char> = HashSet::new();
            for &val in row {
                if vals.contains(&val) {
                    return false;
                }
                if ('1'..='9').contains(&val) {
                    vals.insert(val);
                }
            }
        }

        // check cols
        for i in 0..9 {
            let mut vals: HashSet<char> = HashSet::new();
            for j in 0..9 {
                let val = board[j][i];
                if vals.contains(&val) {
                    return false;
                }
                if ('1'..='9').contains(&val) {
                    vals.insert(val);
                }
            }
        }

        // check boxes
        for i in 0..3 {
            for j in 0..3 {
                let mut vals: HashSet<char> = HashSet::new();
                for k in 0..3 {
                    for l in 0..3 {
                        let val = board[3 * i + k][3 * j + l];
                        if vals.contains(&val) {
                            return false;
                        }
                        if ('1'..='9').contains(&val) {
                            vals.insert(val);
                        }
                    }
                }
            }
        }

        true
    }
}
