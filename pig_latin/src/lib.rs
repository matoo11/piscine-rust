pub fn pig_latin(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            if word.starts_with('a')
                || word.starts_with('e')
                || word.starts_with('i')
                || word.starts_with('o')
                || word.starts_with('u')
            {
                format!("{}ay", word)
            } else if word.starts_with("squ") {
                format!("{}{}ay", &word[3..], &word[..3])
            } else if word.starts_with("qu") {
                format!("{}{}ay", &word[1..], &word[..1])
            } else {
                let i = word.find(|c: char| "aeiou".contains(c)).unwrap();
                format!("{}{}ay", &word[i..], &word[..i])
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::pig_latin;

    #[test]
    fn examples() {
        assert_eq!(pig_latin("igloo"), "iglooay");
        assert_eq!(pig_latin("apple"), "appleay");
        assert_eq!(pig_latin("hello"), "ellohay");
        assert_eq!(pig_latin("square"), "aresquay");
        assert_eq!(pig_latin("xenon"), "enonxay");
        assert_eq!(pig_latin("chair"), "airchay");
        assert_eq!(pig_latin("queen"), "ueenqay");
    }
}