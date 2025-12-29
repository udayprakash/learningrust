impl Solution {
    pub fn merge_alternately(word1: String, word2: String) -> String {
        let mut result = String::new();
        let mut chars1 = word1.chars();
        let mut chars2 = word2.chars();

        loop {
            match (chars1.next(), chars2.next()) {
                (Some(c1), Some(c2)) => {
                    result.push(c1);
                    result.push(c2);
                }
                (Some(c1), None) => result.push(c1),
                (None, Some(c2)) => result.push(c2),
                (None, None) => break,
            }
        }

        result
    }
}

struct Solution;

fn main() {
    // Test cases
    println!("{}", Solution::merge_alternately("abc".to_string(), "pqr".to_string())); // "apbqcr"
    println!("{}", Solution::merge_alternately("ab".to_string(), "pqrs".to_string())); // "apbqrs"
    println!("{}", Solution::merge_alternately("abcd".to_string(), "pq".to_string())); // "apbqcd"
}
