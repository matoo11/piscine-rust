use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    let mut sum = 0;
    for n in list {
        sum += *n;
    }
    sum as f64 / list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
    let mut numbers = list.to_vec();
    numbers.sort();
    let mid = numbers.len() / 2;
    if numbers.len() % 2 == 0 {
        (numbers[mid - 1] + numbers[mid]) / 2
    } else {
        numbers[mid]
    }
}

pub fn mode(list: &[i32]) -> i32 {
    let mut map = HashMap::new();
    for n in list {
        let count = map.entry(*n).or_insert(0);
        *count += 1;
    }
    let mut maxcount = 0;
    let mut answer = 0;

    for (num, count) in map {
        if count > maxcount {
            maxcount = count;
            answer = num;
        }
    }
    answer
}
