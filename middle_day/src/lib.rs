use chrono::{Datelike, NaiveDate, Weekday};

pub fn middle_day(year: u32) -> Option<Weekday> {
    let year = year as i32;
    let first = NaiveDate::from_ymd_opt(year, 1, 1)?;
    let next = NaiveDate::from_ymd_opt(year + 1, 1, 1)?;
    let days = (next - first).num_days();
    if days % 2 == 0 {
        None
    } else {
        Some(
            first
                .checked_add_days(chrono::Days::new((days / 2) as u64))?
                .weekday(),
        )
    }
}