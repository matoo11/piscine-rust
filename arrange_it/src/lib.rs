pub fn arrange_phrase(phrase: &str) -> String {
    let mut words: Vec<&str> = phrase.split_whitespace().collect();

    words.sort_by_key(|word| {
        word.chars().find(|c| c.is_ascii_digit()).unwrap()
    });

    words.join(" ")
}