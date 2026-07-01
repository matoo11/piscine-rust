use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
	Sized
	+ Copy
	+ Add<Output = Self>
	+ Sub<Output = Self>
	+ Mul<Output = Self>
	+ Div<Output = Self>
{
	fn zero() -> Self;
	fn one() -> Self;
}

impl Scalar for u32 {
	fn zero() -> Self {
		0
	}

	fn one() -> Self {
		1
	}
}

impl Scalar for u64 {
	fn zero() -> Self {
		0
	}

	fn one() -> Self {
		1
	}
}

impl Scalar for i32 {
	fn zero() -> Self {
		0
	}

	fn one() -> Self {
		1
	}
}

impl Scalar for i64 {
	fn zero() -> Self {
		0
	}

	fn one() -> Self {
		1
	}
}

impl Scalar for f32 {
	fn zero() -> Self {
		0.0
	}

	fn one() -> Self {
		1.0
	}
}

impl Scalar for f64 {
	fn zero() -> Self {
		0.0
	}

	fn one() -> Self {
		1.0
	}
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Matrix<const W: usize, const H: usize, T>(pub [[T; W]; H])
where
	T: Scalar;

impl<const W: usize, const H: usize, T> Matrix<W, H, T>
where
	T: Scalar,
{
	pub fn zero() -> Self {
		Self([[T::zero(); W]; H])
	}
}

impl<const S: usize, T> Matrix<S, S, T>
where
	T: Scalar,
{
	pub fn identity() -> Self {
		let mut m = Self::zero();

		for i in 0..S {
			m.0[i][i] = T::one();
		}

		m
	}
}