use std::collections::HashMap;

// Solution 1: Sum difference
fn find_the_difference(s: String, t: String) -> char {
    (t.bytes().map(|b| b as i32).sum::<i32>() - s.bytes().map(|b| b as i32).sum::<i32>()) as u8 as char
}

// Solution 2: HashMap frequency count
fn find_the_difference_hashmap(s: String, t: String) -> char {
    let mut counts: HashMap<char, i32> = HashMap::new();
    for c in s.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    for c in t.chars() {
        let count = counts.entry(c).or_insert(0);
        *count -= 1;
        if *count < 0 {
            return c;
        }
    }
    '\0'
}

fn main() {
    println!("{}", find_the_difference("abcd".into(), "abcde".into())); // e
    println!("{}", find_the_difference("".into(), "y".into())); // y
    println!("{}", find_the_difference("a".into(), "aa".into())); // a

    println!("{}", find_the_difference_hashmap("a".into(), "aa".into())); // a
}
