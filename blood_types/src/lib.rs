use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
	A,
	AB,
	B,
	O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
	Positive,
	Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
	pub antigen: Antigen,
	pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
	type Err = ();

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		use Antigen::*;
		use RhFactor::*;

		match s {
			"A+" => Ok(BloodType {
				antigen: A,
				rh_factor: Positive,
			}),
			"A-" => Ok(BloodType {
				antigen: A,
				rh_factor: Negative,
			}),
			"AB+" => Ok(BloodType {
				antigen: AB,
				rh_factor: Positive,
			}),
			"AB-" => Ok(BloodType {
				antigen: AB,
				rh_factor: Negative,
			}),
			"B+" => Ok(BloodType {
				antigen: B,
				rh_factor: Positive,
			}),
			"B-" => Ok(BloodType {
				antigen: B,
				rh_factor: Negative,
			}),
			"O+" => Ok(BloodType {
				antigen: O,
				rh_factor: Positive,
			}),
			"O-" => Ok(BloodType {
				antigen: O,
				rh_factor: Negative,
			}),
			_ => Err(()),
		}
	}
}

impl fmt::Debug for BloodType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let antigen = match self.antigen {
			Antigen::A => "A",
			Antigen::AB => "AB",
			Antigen::B => "B",
			Antigen::O => "O",
		};

		let rh = match self.rh_factor {
			RhFactor::Positive => "+",
			RhFactor::Negative => "-",
		};

		write!(f, "{}{}", antigen, rh)
	}
}

impl BloodType {
	pub fn can_receive_from(self, other: Self) -> bool {
		blood_compatibility(other, self)
	}

	pub fn donors(self) -> Vec<BloodType> {
		let mut donors = Vec::new();

		for blood in all_blood_types() {
			if self.can_receive_from(blood) {
				donors.push(blood);
			}
		}

		donors
	}

	pub fn recipients(self) -> Vec<BloodType> {
		let mut recipients = Vec::new();

		for blood in all_blood_types() {
			if blood.can_receive_from(self) {
				recipients.push(blood);
			}
		}

		recipients
	}
}

fn all_blood_types() -> Vec<BloodType> {
	use Antigen::*;
	use RhFactor::*;

	vec![
		BloodType {
			antigen: AB,
			rh_factor: Positive,
		},
		BloodType {
			antigen: AB,
			rh_factor: Negative,
		},
		BloodType {
			antigen: O,
			rh_factor: Positive,
		},
		BloodType {
			antigen: O,
			rh_factor: Negative,
		},
		BloodType {
			antigen: A,
			rh_factor: Positive,
		},
		BloodType {
			antigen: A,
			rh_factor: Negative,
		},
		BloodType {
			antigen: B,
			rh_factor: Positive,
		},
		BloodType {
			antigen: B,
			rh_factor: Negative,
		},
	]
}

fn blood_compatibility(donor: BloodType, recipient: BloodType) -> bool {
	let antigen_ok = match recipient.antigen {
		Antigen::O => donor.antigen == Antigen::O,
		Antigen::A => donor.antigen == Antigen::A || donor.antigen == Antigen::O,
		Antigen::B => donor.antigen == Antigen::B || donor.antigen == Antigen::O,
		Antigen::AB => true,
	};

	let rh_ok = match recipient.rh_factor {
		RhFactor::Positive => true,
		RhFactor::Negative => donor.rh_factor == RhFactor::Negative,
	};

	antigen_ok && rh_ok
}