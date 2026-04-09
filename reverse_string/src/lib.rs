pub fn rev_str(input: &str) -> String {
    loop {
        let mut result = String::new();
        for c in input.chars().rev() {
            result.push(c);
        }
        return result;
    }
}
