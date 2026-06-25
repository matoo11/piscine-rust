use convert_case::{Case, Casing};

pub fn edit_distance(s1: &str, s2: &str) -> usize {
    let mut dp = vec![vec![0; s2.len() + 1]; s1.len() + 1];

    for i in 0..=s1.len() {
        dp[i][0] = i;
    }

    for j in 0..=s2.len() {
        dp[0][j] = j;
    }

    let a = s1.as_bytes();
    let b = s2.as_bytes();

    for i in 1..=s1.len() {
        for j in 1..=s2.len() {
            if a[i - 1] == b[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1
                    + dp[i - 1][j]
                        .min(dp[i][j - 1])
                        .min(dp[i - 1][j - 1]);
            }
        }
    }

    dp[s1.len()][s2.len()]
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    let is_snake = compared == compared.to_case(Case::Snake);
    let is_camel = compared == compared.to_case(Case::Camel);

    if !is_snake && !is_camel {
        return None;
    }

    let compared = compared.to_lowercase();
    let expected = expected.to_lowercase();

    let distance = edit_distance(&compared, &expected);

    let similarity =
        ((expected.len() - distance) * 100) / expected.len();

    if similarity > 50 {
        Some(format!("{}%", similarity))
    } else {
        None
    }
}