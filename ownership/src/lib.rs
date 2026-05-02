pub fn first_subword(s: String) -> String {
    let mut result = String::new();

    for (i, c) in s.chars().enumerate() {
        if i != 0 && (c.is_uppercase() || c == '_') {
            break;
        }
        result.push(c);
    }

    result
}