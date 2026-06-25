use case::CaseExt;

pub fn expected_variable(a: &str, b: &str) -> Option<String> {
    let a_low = a.to_lowercase();
    let b_low = b.to_lowercase();

    if a_low != a_low.to_camel()
        && a_low != a_low.to_snake()
    {
        return None;
    }

    let distance = edit_distance(&a_low, &b_low);
    let len = b_low.len();

    if len == 0 {
        return None;
    }

    let percent = ((len - distance) * 100) / len;

    if percent > 50 {
        Some(format!("{}%", percent))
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