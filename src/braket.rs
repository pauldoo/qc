use crate::{complex::Complex, matrix::{ColumnVector, RowVector}};

pub type Ket<const N: usize> = ColumnVector<Complex, N>;

pub type Bra<const N: usize> = RowVector<Complex, N>;


impl <const N:usize> Ket<N> {
    pub fn as_bra(&self) -> Bra<N> {
        ket_as_bra(self)
    }
}

impl <const N:usize> Bra<N> {
    pub fn as_ket(&self) -> Ket<N> {
        bra_as_ket(self)
    }
}

pub fn ket_as_bra<const N: usize>(ket: &Ket<N>) -> Bra<N> {
    ket.adjoint()
}

pub fn bra_as_ket<const N: usize>(bra: &Bra<N>) -> Ket<N> {
    bra.adjoint()
}
