use case::CaseExt;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    let lower = compared.to_lowercase();

    if lower != lower.to_snake() && lower != lower.to_camel() {
        return None;
    }

    let distance = edit_distance(&lower, &expected.to_lowercase());

    let similarity = ((expected.len() as isize - distance as isize) as f64
        / expected.len() as f64)
        * 100.0;

    if similarity > 50.0 {
        Some(format!("{}%", similarity.round() as usize))
    } else {
        None
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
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
                dp[i][j] =
                    1 + dp[i - 1][j]
                        .min(dp[i][j - 1])
                        .min(dp[i - 1][j - 1]);
            }
        }
    }

    dp[a.len()][b.len()]
}
