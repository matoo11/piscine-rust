use case::CaseExt;

pub fn expected_variable(a: &str, b: &str) -> Option<String> {
    let is_snake = a == a.to_snake();
    let is_camel = a == a.to_camel();

    if !is_snake && !is_camel {
        return None;
    }

    let distance = edit_distance(&a.to_lowercase(), &b.to_lowercase());

    if distance > b.len() {
        return None;
    }

    let similarity = ((b.len() - distance) * 100) / b.len();

    if similarity > 50 {
        Some(format!("{}%", similarity))
    } else {
        None
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a = a.as_bytes();
    let b = b.as_bytes();

    let mut row: Vec<usize> = (0..=b.len()).collect();

    for i in 1..=a.len() {
        let mut prev = row[0];
        row[0] = i;

        for j in 1..=b.len() {
            let old = row[j];

            if a[i - 1] == b[j - 1] {
                row[j] = prev;
            } else {
                row[j] = 1 + prev.min(row[j]).min(row[j - 1]);
            }

            prev = old;
        }
    }

    row[b.len()]
}