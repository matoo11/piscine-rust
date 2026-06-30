pub fn rotate(input: &str, key: i8) -> String {
    let mut out = String::new();
    let k = key.rem_euclid(26) as u8;
    for c in input.chars() {
        if c.is_ascii_lowercase() {
            let x = c as u8 - b'a';
            out.push(((x + k) % 26 + b'a') as char);
        } else if c.is_ascii_uppercase() {
            let x = c as u8 - b'A';
            out.push(((x + k) % 26 + b'A') as char);
        } else {
            out.push(c);
        }
    }
    out
}