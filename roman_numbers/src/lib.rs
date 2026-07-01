use crate::RomanDigit::*;
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(mut value: u32) -> Self {
        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }

        let mut roman = Vec::new();

        let mut add = |number: u32, digits: &[RomanDigit]| {
            while value >= number {
                value -= number;
                roman.extend_from_slice(digits);
            }
        };

        add(1000, &[M]);
        add(900, &[C, M]);
        add(500, &[D]);
        add(400, &[C, D]);
        add(100, &[C]);
        add(90, &[X, C]);
        add(50, &[L]);
        add(40, &[X, L]);
        add(10, &[X]);
        add(9, &[I, X]);
        add(5, &[V]);
        add(4, &[I, V]);
        add(1, &[I]);

        RomanNumber(roman)
    }
}