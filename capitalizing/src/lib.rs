pub fn capitalize_first(input: &str) -> String {
    let mut final = String::new();

    for (i, c) in input.chars().enumerate() {
        if i == 0 {
            final.push(c.to_ascii_uppercase());
        } else {
            final.push(c);
        }
    }

    final
}

pub fn title_case(input: &str) -> String {
    let mut final = String::new();
    let mut first = true;

    for c in input.chars() {
        if first {
            final.push(c.to_ascii_uppercase());
            first = false;
        } else {
            final.push(c);
        }

        if c == ' ' {
            first = true;
        }
    }

    final
}

pub fn change_case(input: &str) -> String {
    let mut final = String::new();

    for c in input.chars() {
        if c.is_ascii_lowercase() {
            final.push(c.to_ascii_uppercase());
        } else if c.is_ascii_uppercase() {
            final.push(c.to_ascii_lowercase());
        } else {
            final.push(c);
        }
    }

    final
}