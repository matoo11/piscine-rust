use chrono::{Datelike, NaiveDate, Weekday};

pub fn middle_day(year: u32) -> Option<Weekday> {
    let y = year as i32;
    let days = if NaiveDate::from_ymd_opt(y, 2, 29).is_some() {
        366
    } else {
        365
    };
    if days % 2 == 0 {
        return None;
    }
    let middle = (days / 2) + 1;
    Some(
        NaiveDate::from_yo_opt(y, middle as u32)
            .unwrap()
            .weekday(),
    )
}