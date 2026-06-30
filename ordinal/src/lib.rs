pub fn num_to_ordinal(x: u32) -> String {
    let l = if (11..=13).contains(&(x % 100)) {
        "th"
    } else {
        match x % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };

    format!("{}{}", x, l)
}