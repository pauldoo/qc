use num_traits::{One, Zero};

use crate::{ApproxEq, SMALL, braket::Ket, complex::Complex, matrix::Matrix, quantum_state::QuantumState};


pub struct Measurement<const N: usize>(Matrix<Complex, N, N>);

impl <const N: usize> Measurement<N> {
    pub fn new(m: Matrix<Complex, N, N>) -> Self {
        let twice: Matrix<Complex, N, _> = &m * &m;
        assert!(twice.aeq(&m), "measurements should be idempotent");
        assert!(m.adjoint().aeq(&m), "measurements should be their own adjoint");
        Measurement(m)
    }
}

impl <const N: usize> AsRef<Matrix<Complex, N, N>> for Measurement<N> {
    fn as_ref(&self) -> &Matrix<Complex, N, N> {
        &(self.0)
    }
}

/// Forms a projection to measure a single qubit.
pub fn one_bit_projection(s: usize) -> Measurement<2> {
    assert!(s >= 0 && s <= 1);

    Measurement::new(projection::<2>(s))
}

/// Forms a projection to ignore a single qubit.
pub fn one_bit_ignore() -> Measurement<2> {
    Measurement::new(Matrix::<Complex, 2, 2>::one())
}

fn projection<const N: usize>(s: usize) -> Matrix<Complex, N, N> {
    assert!(s >= 0 && s < N);

    Matrix::<Complex, N, N>::from_fn(|r, c| {
        if r == s && c == s {
            Complex::one()
        } else {
            Complex::zero()
        }
    })
}

pub fn likihood<const N: usize>(state: &QuantumState<N>, measurement: &Measurement<N>) -> f64 {
    let result: Complex = ((state.as_ref().as_bra() * (measurement.as_ref() * state.as_ref())).only_element());
    assert!(result.i().aeq(&0.0));
    let result = result.r();
    assert!(result >= -SMALL && result <= 1.0 + SMALL);
    result
}

#[cfg(test)]
mod test {
    use crate::{complex::Complex, matrix::Matrix, measurement::one_bit_projection, assert_aeq};


    #[test]
    fn projection() {

        assert_aeq(
            one_bit_projection(0).as_ref(),

            &Matrix::<Complex, 2, 2>::from_array(&[
                [Complex::from(1, 0), Complex::from(0, 0)],
                [Complex::from(0, 0), Complex::from(0, 0)]
            ])
        );

        assert_aeq(
            one_bit_projection(1).as_ref(),
            &Matrix::<Complex, 2, 2>::from_array(&[
                [Complex::from(0, 0), Complex::from(0, 0)],
                [Complex::from(0, 0), Complex::from(1, 0)]
            ])
        );
    }
}