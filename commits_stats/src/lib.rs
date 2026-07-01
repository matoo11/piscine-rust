use std::collections::HashMap;
use chrono::{DateTime, Datelike};

pub fn commits_per_author(data: &json::JsonValue) -> HashMap<String, u32> {
	let mut result = HashMap::new();

	for commit in data.members() {
		let login = commit["author"]["login"].as_str().unwrap().to_string();

		if result.contains_key(&login) {
			*result.get_mut(&login).unwrap() += 1;
		} else {
			result.insert(login, 1);
		}
	}

	result
}

pub fn commits_per_week(data: &json::JsonValue) -> HashMap<String, u32> {
	let mut result = HashMap::new();

	for commit in data.members() {
		let date = commit["commit"]["author"]["date"].as_str().unwrap();
		let date = DateTime::parse_from_rfc3339(date).unwrap();

		let week = date.iso_week();
		let key = format!("{}-W{}", week.year(), week.week());

		if result.contains_key(&key) {
			*result.get_mut(&key).unwrap() += 1;
		} else {
			result.insert(key, 1);
		}
	}

	result
}