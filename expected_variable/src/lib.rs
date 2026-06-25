use heck::{ToLowerCamelCase, ToSnakeCase};
pub fn edit_distance(a: &str, b: &str) -> usize {
    if a.is_empty() {
        return b.len();
    }
    if b.is_empty() {
        return a.len();
    }

    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();

    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1];

    for i in 0..=a.len() {
        dp[i][0] = i;
    }

    for j in 0..=b.len() {
        dp[0][j] = j;
    }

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
    let compared = compared.to_lowercase();
    let expected = expected.to_lowercase();

    let distance = edit_distance(&compared, &expected);

    let len = expected.len() as f64;
    let similarity = ((len - distance as f64) / len) * 100.0;
    let similarity = similarity.round() as i32;

    if similarity > 50 {
        Some(format!("{}%", similarity))
    } else {
        None
    }
}