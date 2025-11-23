use num_traits::{One, Zero};

use crate::{ResultType, SMALL, braket::Ket, complex::Complex, error::QcError, matrix::ColumnVector, vector_ops::magnitude_squared};

/// A quantum state which can collapse into 'N' possible states.
#[derive(Debug)]
pub struct QuantumState<const N: usize>(pub Ket<N>);

impl <const N: usize> AsRef<Ket<N>> for QuantumState<N> {
    fn as_ref(&self) -> &Ket<N> {
        &(self.0)
    }
}

/// A single qubit has just two possible states.
pub type Qubit = QuantumState<2>;

impl <const N: usize> QuantumState<N> {
    pub fn try_new(state: Ket<N>) -> ResultType<Self> {
        check_normalized(&state)?;
        Ok(Self(state))
    }

    pub fn new(state: Ket<N>) -> Self {
        Self::try_new(state).expect("State should be normalized")
    }

    pub fn in_state(s: usize) -> Self {
        assert!(s < N);
        Self::new(ColumnVector::<Complex, N>::from_fn(|r, c| {
            assert!(c == 0);
            if r == s {
                Complex::one()
            } else {
                Complex::zero()
            }
        }))
    }
}

fn check_normalized<const N: usize>(state: &ColumnVector<Complex, N>) -> ResultType<()> {
    let ms = magnitude_squared(state);
    if (1.0 - ms).abs() <= SMALL {
        Ok(())
    } else {
        Err(QcError::NotNormalized())
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Display;

    use num_traits::{One, Zero};

    use crate::{ApproxEq, complex::Complex, error::QcError, matrix::ColumnVector, quantum_state::QuantumState};



    #[test]
    fn nomalization_checks() {
       assert_eq!(
            None,
            QuantumState::<2>::try_new(ColumnVector::col(&[
                Complex::zero(),
                Complex::one()
            ])).err()
        );

        assert_eq!(
            None,
            QuantumState::<2>::try_new(ColumnVector::col(&[
                Complex::one(),
                Complex::zero()
            ])).err()
        );

        let v = 0.5f64.sqrt();
        assert_eq!(
            None,
            QuantumState::<2>::try_new(ColumnVector::col(&[
                Complex::from(v, 0.0),
                Complex::from(0.0, -v)
            ])).err()
        );

        assert_eq!(
            Some(QcError::NotNormalized()),
            QuantumState::<2>::try_new(ColumnVector::col(&[
                Complex::one(),
                Complex::one()
            ])).err()
        );
    }
}