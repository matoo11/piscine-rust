use std::collections::HashMap;

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    if s1.len() != s2.len() {
        return false;
    }
    let mut map = HashMap::new();
    for c in s1.chars() {
        *map.entry(c).or_insert(0) += 1;
    }
    for c in s2.chars() {
        if map.contains_key(&c) {
            *map.get_mut(&c).unwrap() -= 1;
        } else {
            return false;
        }
    }
    for n in map.values() {
        if *n != 0 {
            return false;
        }
    }
    true
}
