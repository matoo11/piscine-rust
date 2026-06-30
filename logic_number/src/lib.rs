pub fn number_logic(num: u32) -> bool {
    let s = num.to_string();
    let p = s.len() as u32;
    let mut sum = 0;

    for c in s.chars() {
        let d = c.to_digit(10).unwrap();
        sum += d.pow(p);
    }

    sum == num
}