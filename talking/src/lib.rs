pub fn talking(text: &str) -> &str {
    let s = text.trim();

    if s.is_empty() {
        return "Just say something!";
    }

    let a = s.chars().any(|c| c.is_ascii_alphabetic());

    let b = a
        && s.chars()
            .filter(|c| c.is_ascii_alphabetic())
            .all(|c| c.is_ascii_uppercase());

    let q = s.ends_with('?');

    if b && q {
        "Quiet, I am thinking!"
    } else if b {
        "There is no need to yell, calm down!"
    } else if q {
        "Sure."
    } else {
        "Interesting"
    }
}