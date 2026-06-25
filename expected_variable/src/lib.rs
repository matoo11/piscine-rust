use heck::{ToLowerCamelCase, ToSnakeCase};

pub fn edit_distance(a: &str, b: &str) -> usize {
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];

    for i in 0..=a.len() {
        dp[i][0] = i;
    }

    for j in 0..=b.len() {
        dp[0][j] = j;
    }

    let a = a.as_bytes();
    let b = b.as_bytes();

    for i in 1..=a.len() {
        for j in 1..=b.len() {
            if a[i - 1] == b[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + dp[i - 1][j]
                    .min(dp[i][j - 1])
                    .min(dp[i - 1][j - 1]);
            }
        }
    }

    dp[a.len()][b.len()]
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    let lower = compared.to_lowercase();

    let is_snake = lower == lower.to_snake_case();
    let is_camel = compared == compared.to_lower_camel_case();

    if !is_snake && !is_camel {
        return None;
    }

    let distance = edit_distance(
        &compared.to_lowercase(),
        &expected.to_lowercase(),
    );

    let similarity =
        ((expected.len().saturating_sub(distance)) * 100) / expected.len();

    if similarity > 50 {
        Some(format!("{}%", similarity))
    } else {
        None
    }
}