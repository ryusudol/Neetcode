const DIVIDER: &str = "!#";
const EMPTY_INDICATOR: &str = "empty!#";

impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        if strs.len() == 0 {
            return String::from(EMPTY_INDICATOR);
        }
        let mut encoded_str = String::new();
        for (i, s) in strs.iter().enumerate() {
            encoded_str += s;
            if i != strs.len() - 1 {
                encoded_str += DIVIDER;
            }
        }
        encoded_str
    }

    pub fn decode(s: String) -> Vec<String> {
        if s == EMPTY_INDICATOR {
            return vec![];
        }

        let strs = s.split(DIVIDER);
        let mut res = Vec::new();

        for s in strs {
            res.push(String::from(s));
        }

        res
    }
}
