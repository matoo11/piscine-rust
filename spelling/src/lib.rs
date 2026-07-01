pub fn spell(n: u64) -> String {
    number_to_words(n)
}

fn number_to_words(n: u64) -> String {
    let below_20 = [
        "", "one", "two", "three", "four", "five", "six", "seven", "eight",
        "nine", "ten", "eleven", "twelve", "thirteen", "fourteen",
        "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    ];

    let tens = [
        "", "", "twenty", "thirty", "forty", "fifty",
        "sixty", "seventy", "eighty", "ninety",
    ];

    if n == 0 {
        return "zero".to_string();
    }

    if n >= 1_000_000 {
        let mut res = format!("{} million", number_to_words(n / 1_000_000));
        if n % 1_000_000 != 0 {
            res.push(' ');
            res.push_str(&number_to_words(n % 1_000_000));
        }
        return res;
    }

    if n >= 1_000 {
        let mut res = format!("{} thousand", number_to_words(n / 1_000));
        if n % 1_000 != 0 {
            res.push(' ');
            res.push_str(&number_to_words(n % 1_000));
        }
        return res;
    }

    if n >= 100 {
        let mut res = format!("{} hundred", below_20[(n / 100) as usize]);
        if n % 100 != 0 {
            res.push(' ');
            res.push_str(&number_to_words(n % 100));
        }
        return res;
    }

    if n >= 20 {
        let mut res = tens[(n / 10) as usize].to_string();
        if n % 10 != 0 {
            res.push('-');
            res.push_str(below_20[(n % 10) as usize]);
        }
        return res;
    }

    below_20[n as usize].to_string()
}