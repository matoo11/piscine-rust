pub struct Car<'a> {
	pub plate_nbr: &'a str,
	pub model: &'a str,
	pub horse_power: u32,
	pub year: u32,
}

pub struct Truck<'a> {
	pub plate_nbr: &'a str,
	pub model: &'a str,
	pub horse_power: u32,
	pub year: u32,
	pub load_tons: u32,
}

pub trait Vehicle {
	fn model(&self) -> &str;
	fn year(&self) -> u32;
}

impl Vehicle for Car<'_> {
	fn model(&self) -> &str {
		self.model
	}

	fn year(&self) -> u32 {
		self.year
	}
}

impl Vehicle for Truck<'_> {
	fn model(&self) -> &str {
		self.model
	}
	fn year(&self) -> u32 {
		self.year
	}
}

pub fn all_models<'a, const N: usize>(list: [&'a dyn Vehicle; N]) -> [&'a str; N] {
	let mut l = [""; N];
	let mut i = 0;
	while i < N {
		l[i] = list[i].model();
		i += 1;
	}
	l
}