pub fn get_diamond(c: char) -> Vec<String> {
    let size = (c as u8 - b'A') as usize;
    let width = size * 2 + 1;

    let mut res = Vec::new();

    for i in 0..=size {
        res.push(build_line(i, size, width));
    }

    for i in (0..size).rev() {
        res.push(build_line(i, size, width));
    }

    res
}

fn build_line(i: usize, size: usize, width: usize) -> String {
    let ch = (b'A' + i as u8) as char;

    let line = if i == 0 {
        "A".to_string()
    } else {
        let inner = " ".repeat(2 * i - 1);
        format!("{}{}{}", ch, inner, ch)
    };

    let padding = width - line.len();
    let left = padding / 2;
    let right = padding - left;

    format!(
        "{}{}{}",
        " ".repeat(left),
        line,
        " ".repeat(right)
    )
}