use std::{
    fmt::Display, iter::Sum, ops::{Add, Mul}, rc::Rc, usize
};

use num_traits::{Euclid, One, Zero};

use crate::{ApproxEq, Conjugate};

#[derive(PartialEq, Clone, Debug)]
pub struct Matrix<T, const ROWS: usize, const COLS: usize> {
    elems: Vec<T>,
}

pub type ColumnVector<T, const N: usize> = Matrix<T, N, 1>;
pub type RowVector<T, const N: usize> = Matrix<T, 1, N>;


impl<T, const ROWS: usize, const COLS: usize> Matrix<T, ROWS, COLS> {
    pub fn from_fn<F>(mut f: F) -> Self where 
        F: FnMut(usize, usize) -> T
    {
        let mut elems = Vec::with_capacity(ROWS * COLS);
        for r in 0..ROWS {
            for c in 0..COLS {
                elems.push(f(r, c));
            }
        }
        Self { elems }
    }

    fn elems(&self) -> &[[T; COLS]; ROWS] {
        assert!(self.elems.len() == ROWS * COLS);
        let result = self.elems.as_slice().as_chunks::<COLS>();
        assert!(result.0.len() == ROWS && result.1.is_empty());
        let result = result.0.as_chunks::<ROWS>();
        assert!(result.0.len() == 1 && result.1.is_empty());
        &result.0[0]
    }

    fn elems_mut(&mut self) -> &mut [[T; COLS]; ROWS] {
        assert!(self.elems.len() == ROWS * COLS);
        let result = self.elems.as_mut_slice().as_chunks_mut::<COLS>();
        assert!(result.0.len() == ROWS && result.1.is_empty());
        let result = result.0.as_chunks_mut::<ROWS>();
        assert!(result.0.len() == 1 && result.1.is_empty());
        &mut result.0[0]
    }
}

impl<T: Copy> Matrix<T, 1, 1> {
    pub fn only_element(&self) -> T {
        self.elems()[0][0]
    }
}

impl<T: Default, const ROWS: usize, const COLS: usize> Default for Matrix<T, ROWS, COLS> {
    fn default() -> Self {
        Self::from_fn(|_, _| Default::default())
    }
}

impl<T: Clone, const ROWS: usize, const COLS: usize> Matrix<T, ROWS, COLS> {
    pub fn from_array(arr: &[[T; COLS]; ROWS]) -> Self {
        Self::from_fn(|r, c| arr[r][c].clone())
    }

    pub fn transpose(&self) -> Matrix<T, COLS, ROWS> {
        let src = self.elems();
        Matrix::<T, COLS, ROWS>::from_fn(|r, c| src[c][r].clone())
   }
}

impl<T: ApproxEq, const ROWS: usize, const COLS: usize> ApproxEq for Matrix<T, ROWS, COLS> {
    fn aeq(&self, other: &Self) -> bool {
        self.elems().as_flattened().aeq(other.elems().as_flattened())
    }
}

impl<T: Display, const ROWS: usize, const COLS: usize> Display for Matrix<T, ROWS, COLS> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        if ROWS >= 2 {
            write!(f, "\n")?;
        }        
        for (i, row) in self.elems().iter().enumerate() {
            if i >= 1 {
                write!(f, ",\n")?;
            }
            write!(f, "[")?;
            for (i, e) in row.iter().enumerate() {
                if i >= 1 {
                    write!(f, ", ")?;
                }
                write!(f, "{}", e)?;

            }
            write!(f, "]")?;
        }
        if ROWS >= 2 {
            write!(f, "\n")?;
        }        
        write!(f, "]")?;
        Ok(())
    }
}

impl<T: Conjugate, const ROWS: usize, const COLS: usize> Conjugate for Matrix<T, ROWS, COLS> {

    fn conjugate(self: &Self) -> Self {
        let src = self.elems();
        Self::from_fn(|r, c| {
                    src[r][c].conjugate()
        })
    }
}

impl<T: Conjugate + Clone, const ROWS: usize, const COLS: usize> Matrix<T, ROWS, COLS> {
    pub fn adjoint(self: &Self) -> Matrix<T, COLS, ROWS> {
        self.conjugate().transpose()
    }
}

impl<T: Copy + Mul, const ROWS: usize, const COLS: usize> Matrix<T, ROWS, COLS> {
    pub fn tensor<const RHS_ROWS: usize, const RHS_COLS: usize>(&self, rhs: &Matrix<T, RHS_ROWS, RHS_COLS>) -> 
        Matrix<<T as Mul>::Output, {ROWS * RHS_ROWS}, {COLS * RHS_COLS}>
    {
        let src1 = self.elems();
        let src2 = rhs.elems();
        Matrix::<<T as Mul>::Output, {ROWS * RHS_ROWS}, {COLS * RHS_COLS}>::from_fn(|r, c| {
            src1[r / RHS_ROWS][c / RHS_COLS] * src2[r % RHS_ROWS][c % RHS_COLS]
        })
    }
}

impl<T: Clone, const N: usize> Matrix<T, N, 1> {
    /// Construct a column vector.
    pub fn col(elems: &[T; N]) -> Self {
        Self::from_fn(|r, _| elems[r].clone())
    }
}

impl<T: Clone, const N: usize> Matrix<T, 1, N> {
    /// Construct a column vector.
    pub fn row(elems: &[T; N]) -> Self {
        Self::from_fn(|_, c| elems[c].clone())
    }
}

impl<T: Copy + One + Zero + Sum, const SIZE: usize> One for Matrix<T, SIZE, SIZE> {
    fn one() -> Self {
        Self::from_fn(|r, c| if r == c { T::one() } else { T::zero() })
    }
}

impl<T: Copy + Zero, const ROWS: usize, const COLS: usize> Zero for Matrix<T, ROWS, COLS> {
    fn zero() -> Self {
        Self::from_fn(|_, _| T::zero() )
    }

    fn is_zero(&self) -> bool {
        self.elems().iter().all(|row| row.iter().all(|e| e.is_zero()))
    }
}

impl<T: Copy + Add, const ROWS: usize, const COLS: usize> Add for &Matrix<T, ROWS, COLS>
{
    type Output = Matrix<T::Output, ROWS, COLS>;

    fn add(self, rhs: Self) -> Self::Output {
        let src1 = self.elems();
        let src2 = rhs.elems();
        Self::Output::from_fn(|r, c| {
            src1[r][c] + src2[r][c]
        })
    }
}

impl<T: Copy + Mul, const ROWS_LEFT: usize, const COLS_LEFT: usize, const COLS_RIGHT: usize>
    Mul<&Matrix<T, COLS_LEFT, COLS_RIGHT>> for &Matrix<T, ROWS_LEFT, COLS_LEFT>
    where <T as Mul>::Output : Sum
{
    type Output = Matrix<T::Output, ROWS_LEFT, COLS_RIGHT>;

    fn mul(self, rhs: &Matrix<T, COLS_LEFT, COLS_RIGHT>) -> Self::Output {
        let src1 = self.elems();
        let src2 = rhs.elems();

        Self::Output::from_fn(|r, c| {
            (0..COLS_LEFT)
                    .map(|i| src1[r][i] * src2[i][c])
                    .sum()
        })
    }
}

impl<T: Copy + Add, const ROWS: usize, const COLS: usize> Add for Matrix<T, ROWS, COLS>
{
    type Output = Matrix<T::Output, ROWS, COLS>;

    fn add(self, rhs: Self) -> Self::Output {
        &self + &rhs
    }
}

impl<T: Copy + Mul, const ROWS_LEFT: usize, const COLS_LEFT: usize, const COLS_RIGHT: usize>
    Mul<Matrix<T, COLS_LEFT, COLS_RIGHT>> for Matrix<T, ROWS_LEFT, COLS_LEFT>
    where <T as Mul>::Output: Sum
{
    type Output = Matrix<T::Output, ROWS_LEFT, COLS_RIGHT>;

    fn mul(self, rhs: Matrix<T, COLS_LEFT, COLS_RIGHT>) -> Self::Output {
        &self * &rhs
    }
}

#[cfg(test)]
mod tests {
    use num_traits::{One, Zero};

    use crate::{complex::Complex, matrix::{ColumnVector, Matrix, RowVector}, Conjugate};

    #[test]
    fn default() {
        let m: Matrix<i32, 2, 2> = Default::default();
        assert_eq!(m, Matrix::from_array(&[[0, 0], [0, 0]]));
    }

    #[test]
    fn zero() {
        let m: Matrix<i32, 3, 3> = Zero::zero();
        assert_eq!(m, Matrix::from_array(&[[0, 0, 0], [0, 0, 0], [0, 0, 0]]));
    }

    #[test]
    fn one() {
        let m: Matrix<i32, 3, 3> = One::one();
        assert_eq!(m, Matrix::from_array(&[[1, 0, 0], [0, 1, 0], [0, 0, 1]]));
    }

    #[test]
    fn multiply() {
        let a: Matrix<i32, 2, 3> = Matrix::from_array(&[[1, 2, 3], [4, 5, 6]]);
        let b: Matrix<i32, 3, 4> = Matrix::from_array(&[[1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]]);
        let r: Matrix<_, 2, 4> = a * b;

        assert_eq!(
            r,
            Matrix::from_array(&[
                [
                    1 * 1 + 2 * 5 + 3 * 9,
                    1 * 2 + 2 * 6 + 3 * 10,
                    1 * 3 + 2 * 7 + 3 * 11,
                    1 * 4 + 2 * 8 + 3 * 12,
                ],
                [
                    4 * 1 + 5 * 5 + 6 * 9,
                    4 * 2 + 5 * 6 + 6 * 10,
                    4 * 3 + 5 * 7 + 6 * 11,
                    4 * 4 + 5 * 8 + 6 * 12,
                ]
            ])
        );
    }

    #[test]
    fn vectors() {
        let a: RowVector<i32, 2> = Matrix::row(&[1, 2]);
        let b: ColumnVector<i32, 2> = Matrix::col(&[3, 4]);

        assert_eq!(&a * &b, Matrix::from_array(&[[11]]));
        assert_eq!(b * a, Matrix::from_array(&[[3, 6], [4, 8]]));
    }

    #[test]
    fn addition() {
        let a: Matrix<i32, 2, 3> = Matrix::from_array(&[[1, 2, 3], [4, 5, 6]]);
        let b: Matrix<i32, 2, 3> = Matrix::from_array(&[[2, 4, 6], [8, 10, 12]]);

        assert_eq!(&a + &b, Matrix::from_array(&[[3, 6, 9], [12, 15, 18]]));
    }

    #[test]
    fn transpose() {
        let a: Matrix<i32, 2, 3> = Matrix::from_array(&[[1, 2, 3], [4, 5, 6]]);

        assert_eq!(a.transpose(), Matrix::from_array(&[[1, 4], [2, 5], [3, 6]]));
    }

    #[test]
    fn conjugate() {
        let a: Matrix<Complex, 1, 2> = Matrix::from_array(&[
            [Complex::from(1, 2), Complex::from(3, 4)]
        ]);

        assert_eq!(a.conjugate(), Matrix::from_array(&[
            [Complex::from(1, -2), Complex::from(3, -4)]
        ]));
    }
    #[test]
    fn adjoint() {
        let a: Matrix<Complex, 1, 2> = Matrix::from_array(&[
            [Complex::from(1, 2), Complex::from(3, 4)]
        ]);

        assert_eq!(a.adjoint(), Matrix::from_array(&[
            [Complex::from(1, -2)], [Complex::from(3, -4)]
        ]));
    }

    #[test]
    fn tensor() {
        let a = Matrix::row(&[1, 2]);
        let b = Matrix::row(&[3, 4, 5]);

        let at = a.transpose();
        let bt = b.transpose();

        assert_eq!(a.tensor(&b), Matrix::row(&[3, 4, 5, 6, 8, 10]));
        assert_eq!(at.tensor(&bt), Matrix::col(&[3, 4, 5, 6, 8, 10]));

        assert_eq!(a.tensor(&bt), Matrix::from_array(&[
            [3, 6],
            [4, 8],
            [5, 10]
        ]));

        assert_eq!(at.tensor(&b), Matrix::from_array(&[
            [3, 4, 5],
            [6, 8, 10]
        ]));
    }

}
