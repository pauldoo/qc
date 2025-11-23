use crate::{complex::Complex, matrix::ColumnVector, SMALL};

pub fn magnitude_squared<const N: usize>(v: &ColumnVector<Complex, N>) -> f64 {
    let r = (&v.adjoint() * v).only_element();
    assert!(r.i().abs() <= SMALL);
    r.r()
}