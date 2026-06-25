pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let mut result = Vec::new();

    for word in s.split_whitespace() {
        let value = if word.ends_with('k') {
            let num = &word[..word.len() - 1];
            (num.parse::<f32>().unwrap() * 1000.0) as u32
        } else {
            word.parse::<u32>().unwrap()
        };

        result.push(Box::new(value));
    }

    result
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut result = Vec::new();

    for n in a {
        result.push(*n);
    }

    result
}