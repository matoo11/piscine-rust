use std::collections::HashMap;

pub fn bigger(h: HashMap<&str, i32>) -> i32 {
    let mut big = i32::MIN;

    for n in h.values() {
        if *n > big {
            big = *n;
        }
    }

    big
}