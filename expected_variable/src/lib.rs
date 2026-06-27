pub fn expected_variable(a: &str, b: &str) -> Option<String> {
    if !check_case(a) {
        return None;
    }

    let x = a.to_lowercase();
    let y = b.to_lowercase();

    let d = edit_distance(&x, &y);

    let n = y.len() as f64;
    let p = ((n - d as f64) / n) * 100.0;

    if p > 50.0 {
        Some(format!("{:.0}%", p))
    } else {
        None
    }
}

fn check_case(s: &str) -> bool {
    snake(s) || camel(s)
}

fn snake(s: &str) -> bool {
    s.contains('_') && s.chars().all(|c| c.is_alphanumeric() || c == '_')
}

fn camel(s: &str) -> bool {
    !s.contains('_')
        && s.chars().all(|c| c.is_alphanumeric())
        && s.chars().any(|c| c.is_uppercase())
}

pub fn edit_distance(a: &str, b: &str) -> usize {
    let n = a.len();
    let m = b.len();

    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }

    let mut dp = vec![vec![0; m + 1]; n + 1];

    for i in 0..=n {
        dp[i][0] = i;
    }

    for j in 0..=m {
        dp[0][j] = j;
    }

    let x = a.as_bytes();
    let y = b.as_bytes();

    for i in 1..=n {
        for j in 1..=m {
            if x[i - 1] == y[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + std::cmp::min(
                    std::cmp::min(dp[i - 1][j], dp[i][j - 1]),
                    dp[i - 1][j - 1],
                );
            }
        }
    }

    dp[n][m]
}
