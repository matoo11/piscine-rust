pub fn capitalize_first(input: &str) -> String {
    let mut result = String::new();

    for (i, c) in input.chars().enumerate() {
        if i == 0 {
            result.push(c.to_ascii_uppercase());
        } else {
            result.push(c);
        }
    }

    result
}

pub fn title_case(input: &str) -> String {
    let mut result = String::new();
    let mut first = true;

    for c in input.chars() {
        if first {
            result.push(c.to_ascii_uppercase());
            first = false;
        } else {
            result.push(c);
        }

        if c.is_whitespace() {
            first = true;
        }
    }

    result
}

pub fn change_case(input: &str) -> String {
    let mut result = String::new();

    for c in input.chars() {
        if c.is_ascii_lowercase() {
            result.push(c.to_ascii_uppercase());
        } else if c.is_ascii_uppercase() {
            result.push(c.to_ascii_lowercase());
        } else {
            result.push(c);
        }
    }

    result
}