pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut result = Vec::new();

    for name in names {
        let parts: Vec<&str> = name.split(' ').collect();

        let first = parts[0];
        let last = parts[1];

        let initial = format!(
            "{}. {}.",
            first.chars().next().unwrap(),
            last.chars().next().unwrap()
        );

        result.push(initial);
    }

    result
}