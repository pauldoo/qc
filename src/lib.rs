use crate::{complex::Complex, matrix::ColumnVector};

mod complex;
mod matrix;

/// A quantum state which can collapse into 'N' possible states.
struct QuantumState<const N: usize>{
    state: ColumnVector<Complex, N>
}


/// A single qubit has just two possible states.
type Qubit = QuantumState<2>;

trait Conjugate {
    fn conjugate(self: &Self) -> Self;
}
