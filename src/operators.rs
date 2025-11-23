use num_traits::{Float, One, Zero};

use crate::{ApproxEq, complex::Complex, matrix::Matrix};

pub struct Operator<const N: usize>(Matrix<Complex, N, N>);

impl <const N: usize> Operator<N> {
    pub fn new(m: Matrix<Complex, N, N>) -> Self {
        assert!(
            Matrix::<Complex, N, N>::one().aeq(
                &(&m * &m.adjoint())
            ),
            "Operators should be unitary"
        );
        Self(m)
    }
}

pub fn identity<const N: usize>() -> Operator<N> {
    Operator::new(
        Matrix::<Complex, N, N>::one()
    )
}

pub fn not() -> Operator<2> {
    Operator::new(
        Matrix::<Complex, 2, 2>::from_array(&[
            [Complex::zero(), Complex::one()],
            [Complex::one(), Complex::zero()],
        ])
    )
}

pub fn controlled_not() -> Operator<4> {
    let one = Complex::one();
    let zero = Complex::zero();
    Operator::new(
        Matrix::<Complex, 4, 4>::from_array(&[
            [one, zero, zero, zero],
            [zero, one, zero, zero],
            [zero, zero, zero, one],
            [zero, zero, one, zero],
        ])
    )
}

pub fn hadamard() -> Operator<2> {
    let v = Complex::from(0.5f64.sqrt(), 0.0);
    Operator::new(
        Matrix::<Complex, 2, 2>::from_array(&[
            [v, v],
            [v, v * (-1.0)],
        ])
    )
}

impl <const N: usize> AsRef<Matrix<Complex, N, N>> for Operator<N> {
    fn as_ref(&self) -> &Matrix<Complex, N, N> {
        &(self.0)
    }
}
