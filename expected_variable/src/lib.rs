pub fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    let mut dp: Vec<usize> = (0..=b.len()).collect();

    for i in 1..=a.len() {
        let mut prev = dp[0];
        dp[0] = i;

        for j in 1..=b.len() {
            let temp = dp[j];

            if a[i - 1] == b[j - 1] {
                dp[j] = prev;
            } else {
                dp[j] = 1 + prev.min(dp[j]).min(dp[j - 1]);
            }

            prev = temp;
        }
    }

    dp[b.len()]
}

fn valid_name(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }

    for c in s.chars() {
        if !c.is_alphanumeric() && c != '_' {
            return false;
        }
    }

    true
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    if !valid_name(compared) {
        return None;
    }

    let compared = compared.to_lowercase();
    let expected = expected.to_lowercase();

    let distance = edit_distance(&compared, &expected);
    let len = expected.chars().count();

    if len == 0 {
        return None;
    }

    let similarity =
        ((len.saturating_sub(distance)) as f64 / len as f64 * 100.0).round();

    if similarity > 50.0 {
        Some(format!("{}%", similarity as u32))
    } else {
        None
    }
}