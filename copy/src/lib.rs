pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    (c, (c as f64).exp(), (c.abs() as f64).ln())
}

pub fn str_function(a: String) -> (String, String) {
    let mut result = String::new();

    for n in a.split_whitespace() {
        let x: f64 = n.parse().unwrap();
        result.push_str(&format!("{} ", x.exp()));
    }

    result.pop();

    (a, result)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let mut logs = Vec::new();

    for n in &b {
        logs.push((n.abs() as f64).ln());
    }

    (b, logs)
}