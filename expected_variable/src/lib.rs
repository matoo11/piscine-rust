fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    let mut dp: Vec<usize> = (0..=b.len()).collect();

    for i in 1..=a.len() {
        let mut old = dp[0];
        dp[0] = i;

        for j in 1..=b.len() {
            let temp = dp[j];

            if a[i - 1] == b[j - 1] {
                dp[j] = old;
            } else {
                dp[j] = 1 + old.min(dp[j]).min(dp[j - 1]);
            }

            old = temp;
        }
    }

    dp[b.len()]
}

fn valid_case(s: &str) -> bool {
    if s.is_empty() || s.contains(' ') {
        return false;
    }

    s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

pub fn expected_variable(a: &str, b: &str) -> Option<String> {
    if !valid_case(a) {
        return None;
    }

    let a = a.to_lowercase();
    let b = b.to_lowercase();

    let distance = edit_distance(&a, &b);
    let len = b.chars().count();

    if len == 0 {
        return None;
    }

    let percent = ((len.saturating_sub(distance)) * 100) / len;

    if percent > 50 {
        Some(format!("{}%", percent))
    } else {
        None
    }
}