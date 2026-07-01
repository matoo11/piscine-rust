use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
	Sized + Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
	type Item;

	fn zero() -> Self::Item;
	fn one() -> Self::Item;
}

impl Scalar for u32 {
	type Item = Self;

	fn zero() -> Self::Item {
		0
	}

	fn one() -> Self::Item {
		1
	}
}

impl Scalar for u64 {
	type Item = Self;

	fn zero() -> Self::Item {
		0
	}

	fn one() -> Self::Item {
		1
	}
}

impl Scalar for i32 {
	type Item = Self;

	fn zero() -> Self::Item {
		0
	}

	fn one() -> Self::Item {
		1
	}
}

impl Scalar for i64 {
	type Item = Self;

	fn zero() -> Self::Item {
		0
	}

	fn one() -> Self::Item {
		1
	}
}

impl Scalar for f32 {
	type Item = Self;

	fn zero() -> Self::Item {
		0.0
	}

	fn one() -> Self::Item {
		1.0
	}
}

impl Scalar for f64 {
	type Item = Self;

	fn zero() -> Self::Item {
		0.0
	}

	fn one() -> Self::Item {
		1.0
	}
}

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar<Item = T>> Add for Vector<T> {
	type Output = Option<Self>;

	fn add(self, rhs: Self) -> Self::Output {
		if self.0.len() != rhs.0.len() {
			return None;
		}

		let mut values = Vec::new();

		for i in 0..self.0.len() {
			values.push(self.0[i] + rhs.0[i]);
		}

		Some(Vector(values))
	}
}

impl<T: Scalar<Item = T>> Vector<T> {
	pub fn dot(self, rhs: Self) -> Option<T> {
		if self.0.len() != rhs.0.len() {
			return None;
		}

		let mut total = T::zero();

		for i in 0..self.0.len() {
			total = total + self.0[i] * rhs.0[i];
		}

		Some(total)
	}
}

