use std::ops::{Add, Sub, Mul, Div};

pub trait Scalar:
	Sized + Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
	fn zero() -> Self;
	fn one() -> Self;
}

impl Scalar for u32 { fn zero() -> Self { 0 } fn one() -> Self { 1 } }
impl Scalar for u64 { fn zero() -> Self { 0 } fn one() -> Self { 1 } }
impl Scalar for i32 { fn zero() -> Self { 0 } fn one() -> Self { 1 } }
impl Scalar for i64 { fn zero() -> Self { 0 } fn one() -> Self { 1 } }
impl Scalar for f32 { fn zero() -> Self { 0.0 } fn one() -> Self { 1.0 } }
impl Scalar for f64 { fn zero() -> Self { 0.0 } fn one() -> Self { 1.0 } }

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Matrix<const W: usize, const H: usize, T>(pub [[T; W]; H]);

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize, const H: usize, T>(pub Matrix<W, H, T>);

impl<const W: usize, const H: usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
	fn from(value: [[T; W]; H]) -> Self {
		Self(Matrix(value))
	}
}

impl<const W: usize, const H: usize, T> Add for Wrapper<W, H, T>
where
	T: Scalar,
{
	type Output = Self;

	fn add(self, rhs: Self) -> Self::Output {
		let mut result = [[T::zero(); W]; H];

		for i in 0..H {
			for j in 0..W {
				result[i][j] = self.0 .0[i][j] + rhs.0 .0[i][j];
			}
		}

		Wrapper(Matrix(result))
	}
}

impl<const W: usize, const H: usize, T> Sub for Wrapper<W, H, T>
where
	T: Scalar,
{
	type Output = Self;

	fn sub(self, rhs: Self) -> Self::Output {
		let mut result = [[T::zero(); W]; H];

		for i in 0..H {
			for j in 0..W {
				result[i][j] = self.0 .0[i][j] - rhs.0 .0[i][j];
			}
		}

		Wrapper(Matrix(result))
	}
}

impl<const S: usize, T> Mul for Wrapper<S, S, T>
where
	T: Scalar,
{
	type Output = Self;

	fn mul(self, rhs: Self) -> Self::Output {
		let mut result = [[T::zero(); S]; S];

		for i in 0..S {
			for j in 0..S {
				let mut sum = T::zero();

				for k in 0..S {
					sum = sum + self.0 .0[i][k] * rhs.0 .0[k][j];
				}

				result[i][j] = sum;
			}
		}

		Wrapper(Matrix(result))
	}
}