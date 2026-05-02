pub fn first_subword(s: String) -> String {
    let mut result = String::new();
    for c in s.chars() {
        if c.is_uppercase() || c == '_' {
            break;
        }
        result.push(c);
    }

    result
}