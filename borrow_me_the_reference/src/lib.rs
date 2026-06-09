pub fn delete_and_backspace(s: &mut String) {
    let chars: Vec<char> = s.chars().collect();
    let mut res = String::new();
    let mut i = 0;

    while i < chars.len() {
        if chars[i] == '-' {
            res.pop();
        } else if chars[i] == '+' {
            i += 1; // skip the next character
        } else {
            res.push(chars[i]);
        }
        i += 1;
    }

    *s = res;
}

pub fn do_operations(v: &mut [String]) {
    for s in v {
        if let Some(pos) = s.find('+') {
            let a: i32 = s[..pos].parse().unwrap();
            let b: i32 = s[pos + 1..].parse().unwrap();
            *s = (a + b).to_string();
        } else if let Some(pos) = s.find('-') {
            let a: i32 = s[..pos].parse().unwrap();
            let b: i32 = s[pos + 1..].parse().unwrap();
            *s = (a - b).to_string();
        }
    }
}