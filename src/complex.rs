use crate::Conjugate;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Complex {
    r: f64,
    i: f64,
}

impl Complex {
    pub const fn new(r: f64, i: f64) -> Self {
        assert!(!r.is_nan() && !r.is_infinite() && !i.is_nan() && !i.is_infinite());
        Self { r: r, i: i }
    }

    pub fn from<T: Into<f64>>(r: T, i: T) -> Self {
        Self::new(r.into(), i.into())
    }

    pub const I: Self = Self::new(0.0, 1.0);

    pub const ONE: Self = Self::new(1.0, 0.0);
}

impl<T> From<T> for Complex
where
    T: Into<f64>,
{
    fn from(value: T) -> Self {
        Self::new(value.into(), 0.0)
    }
}

impl std::ops::AddAssign for Complex {
    fn add_assign(&mut self, rhs: Self) {
        self.r += rhs.r;
        self.i += rhs.i;
    }
}

impl std::ops::MulAssign for Complex {
    fn mul_assign(&mut self, rhs: Self) {
        *self = (*self) * rhs;
    }
}

impl std::ops::Add for Complex {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut r = self;
        r += rhs;
        r
    }
}

impl std::ops::Mul for Complex {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        Self::new(
            self.r * rhs.r - (self.i * rhs.i),
            self.r * rhs.i + self.i * rhs.r,
        )
    }
}

impl Conjugate for Complex {
    /// Complex conjugate.
    fn conjugate(self: &Self) -> Self {
        Self::new(self.r, -self.i)
    }
}

#[cfg(test)]
mod tests {
    use crate::{Conjugate, complex::Complex};

    #[test]
    fn conjugate() {
        let c = Complex::from(10, 20);
        assert_eq!(c.conjugate(), Complex::from(10, -20));
        assert_eq!(c.conjugate().conjugate(), c);
    }

    #[test]
    fn addition() {
        let a = Complex::from(2, 3);
        let b = Complex::from(4, 5);
        assert_eq!(a + b, Complex::from(6, 8));
        let mut c = b;
        c += a;
        assert_eq!(c, Complex::from(6, 8));
    }

    #[test]
    fn multiplication() {
        let a = Complex::from(2, 3);
        let b = Complex::from(4, 5);
        assert_eq!(a * b, Complex::from(-7, 22));
        let mut c = b;
        c *= a;
        assert_eq!(c, Complex::from(-7, 22));
    }

    #[test]
    fn into_conversion() {
        let c: Complex = 6.into();
        assert_eq!(c, Complex::new(6.0, 0.0));

        let c: Complex = Complex::ONE * 5.into() + Complex::I * 6.into();
        assert_eq!(c, Complex::new(5.0, 6.0));
    }
}
