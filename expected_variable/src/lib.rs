use case::CaseExt;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    let is_snake = compared.chars().all(|c| c.is_ascii_lowercase() || c == '_');

    let is_camel = compared
        .chars()
        .next()
        .map_or(false, |c| c.is_ascii_lowercase())
        && compared.chars().any(|c| c.is_ascii_uppercase());
    if !is_snake && !is_camel {
        return None;
    }

    let compared = compared.to_lowercase();
    let expected = expected.to_lowercase();

    let distance = edit_distance(&compared, &expected);

    if distance > expected.len() {
        return None;
    }

    let similarity = ((expected.len() - distance) * 100) / expected.len();

    if similarity > 50 {
        Some(format!("{}%", similarity))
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
                dp[i][j] = 1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
            }
        }
    }

    dp[a.len()][b.len()]
}
