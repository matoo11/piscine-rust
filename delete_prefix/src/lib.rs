pub fn delete_prefix<'a>(prefix: &str, s: &'a str) -> Option<&'a str> {
	if s.starts_with(prefix) {
		let index = prefix.len();
		let result = &s[index..];
		Some(result)
	} else {
		None
	}
}