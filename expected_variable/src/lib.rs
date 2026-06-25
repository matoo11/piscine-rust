fn edit_distance_limit(a: &[char], b: &[char], limit: usize) -> usize {
    if a.len().abs_diff(b.len()) > limit {
        return limit + 1;
    }

    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0; b.len() + 1];

    for i in 1..=a.len() {
        curr[0] = i;
        let mut best = curr[0];

        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };

            curr[j] = (prev[j] + 1)
                .min(curr[j - 1] + 1)
                .min(prev[j - 1] + cost);

            best = best.min(curr[j]);
        }

        if best > limit {
            return limit + 1;
        }

        prev.clone_from(&curr);
    }

    prev[b.len()]
}

fn valid_case(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }

    s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

pub fn expected_variable(a: &str, b: &str) -> Option<String> {
    if !valid_case(a) || b.is_empty() {
        return None;
    }

    let a = a.to_lowercase();
    let b = b.to_lowercase();

    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();

    let limit = b_chars.len() / 2;
    let distance = edit_distance_limit(&a_chars, &b_chars, limit);

    if distance > limit {
        return None;
    }

    let percent =
        (((b_chars.len() - distance) as f64 / b_chars.len() as f64) * 100.0)
            .round() as usize;

    if percent > 50 {
        Some(format!("{}%", percent))
    } else {
        None
    }
}