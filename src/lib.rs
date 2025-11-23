#![allow(incomplete_features)]
#![feature(generic_const_exprs)]
#![warn(clippy::all)]

use std::fmt::Display;

use num_traits::{One, Zero};

use crate::{braket::Ket, complex::Complex, error::QcError, matrix::{ColumnVector, Matrix}, vector_ops::magnitude_squared};

pub mod complex;
pub mod matrix;
pub mod error;
pub mod vector_ops;
pub mod measurement;
pub mod braket;
pub mod quantum_state;
pub mod operators;

type ResultType<T> = Result<T, QcError>;

trait Conjugate {
    fn conjugate(self: &Self) -> Self;
}

pub const SMALL: f64 = 1e-4f64;

/// Approximately equal.
pub trait ApproxEq {
    /// Approximately equal.
    fn aeq(&self, other: &Self) -> bool;

    /// Not approximately equal.
    fn naeq(&self, other: &Self) -> bool {
        !self.aeq(other)
    }
}

impl ApproxEq for f64 {

    fn aeq(&self, other: &Self) -> bool {
        assert!(!self.is_nan() && !self.is_infinite() && !other.is_nan() && !other.is_infinite());
        (self - other).abs() <= SMALL
    }
}

impl <T> ApproxEq for [T]
    where T: ApproxEq
{
    fn aeq(&self, other: &Self) -> bool {
        assert_eq!(self.len(), other.len(), "Approximate equality only defined for same length slices.");
        self.iter().zip(other.iter()).all(|(a, b)| a.aeq(b))
    }
}

pub fn assert_aeq<T: ApproxEq + Display>(actual: &T, expected: &T) {
    assert!(actual.aeq(expected), "Actual = {}, Expected = {}", actual, expected)
}
