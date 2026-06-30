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
    let l = (b'A' + i as u8) as char;
    if i == 0 {
        let mut line = " ".repeat(size);
        line.push('A');
        line.push_str(&" ".repeat(size));
        return line;
    }

    let outer = " ".repeat(size - i);
    let inner = " ".repeat(2 * i - 1);

    format!("{}{}{}{}", outer, l, inner, l)
}