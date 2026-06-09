pub fn delete_and_backspace(s: &mut String) {
    let mut new = String::new();

    for c in s.chars() {
        if c == '-' {
            new.pop();
        } else if c != '+' {
            new.push(c);
        }
    }

    *s = new;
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