use num_traits::NumAssignRef;
use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub};
use std::ops::{Index, IndexMut};

// Trait alias

pub trait Scalar: Copy + NumAssignRef + Neg<Output = Self> + Sum {}
impl<T> Scalar for T where T: Copy + NumAssignRef + Neg<Output = T> + Sum {}

// Base type

#[derive(Debug, PartialEq, Eq, Hash, Clone, Ord, PartialOrd)]
pub struct Matrix<T: Scalar> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T: Scalar> Matrix<T> {
    pub fn zero(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![T::zero(); rows * cols],
        }
    }

    pub fn identity(dim: usize) -> Self {
        let mut ret = Self::zero(dim, dim);
        for k in 0..dim {
            ret.data[k * dim + k] = T::one();
        }
        ret
    }

    pub fn from_iterator(iter: impl Iterator<Item = T>, rows: usize, cols: usize) -> Self {
        let data = iter.collect::<Vec<T>>();
        assert_eq!(data.len(), rows * cols);
        Self { rows, cols, data }
    }

    pub fn from_vals(vals: &[T], rows: usize, cols: usize) -> Self {
        assert_eq!(vals.len(), rows * cols);
        Self {
            rows,
            cols,
            data: vals.to_vec(),
        }
    }

    pub fn size(&self) -> usize {
        self.rows * self.cols
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn row(&self, row: usize) -> &[T] {
        &self.data[self.cols * row..self.cols * (row + 1)]
    }

    pub fn col(&self, col: usize) -> impl Iterator<Item = &T> {
        (0..self.rows).map(move |row| &self.data[self.cols * row + col])
    }

    pub fn unary<U: Scalar>(&self, op: &dyn Fn(&T) -> U) -> Matrix<U> {
        let data = self.data.iter().map(|t| op(t)).collect::<Vec<U>>();
        Matrix::<U> {
            rows: self.rows,
            cols: self.cols,
            data,
        }
    }

    pub fn binary<U: Scalar, V: Scalar>(
        &self,
        rhs: &Matrix<U>,
        op: &dyn Fn(&T, &U) -> V,
    ) -> Matrix<V> {
        let data = self
            .data
            .iter()
            .zip(rhs.data.iter())
            .map(|(t, u)| op(t, u))
            .collect::<Vec<V>>();
        Matrix::<V> {
            rows: self.rows,
            cols: self.cols,
            data,
        }
    }
}

// Multiplication

fn gemm<T: Scalar>(lhs: &Matrix<T>, rhs: &Matrix<T>) -> Matrix<T> {
    assert_eq!(lhs.cols(), rhs.rows());

    let mut ret = Matrix::<T>::zero(lhs.rows(), rhs.cols());
    for i in 0..lhs.rows() {
        for j in 0..rhs.cols() {
            (0..lhs.cols()).for_each(|k| {
                ret[(i, j)] += lhs[(i, k)] * rhs[(k, j)];
            });
        }
    }
    ret
}

// Index traits

impl<T: Scalar> Index<(usize, usize)> for Matrix<T> {
    type Output = T;
    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.data[self.cols * row + col]
    }
}

impl<T: Scalar> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        &mut self.data[self.cols * row + col]
    }
}

// Operator traits

impl<T: Scalar> Add for &Matrix<T> {
    type Output = Matrix<T>;
    fn add(self, rhs: &Matrix<T>) -> Self::Output {
        assert_eq!(self.rows, rhs.rows);
        assert_eq!(self.cols, rhs.cols);
        let data = self
            .data
            .iter()
            .zip(rhs.data.iter())
            .map(|(a, b)| *a + *b)
            .collect::<Vec<T>>();
        Self::Output {
            rows: self.rows,
            cols: self.cols,
            data,
        }
    }
}

impl<T: Scalar> AddAssign for Matrix<T> {
    fn add_assign(&mut self, rhs: Matrix<T>) {
        assert_eq!(self.rows, rhs.rows);
        assert_eq!(self.cols, rhs.cols);
        for k in 0..self.size() {
            self.data[k] += rhs.data[k];
        }
    }
}

impl<T: Scalar> Neg for &Matrix<T> {
    type Output = Matrix<T>;
    fn neg(self) -> Self::Output {
        self.unary(&|x| -*x)
    }
}

impl<T: Scalar> Sub for &Matrix<T> {
    type Output = Matrix<T>;
    fn sub(self, rhs: &Matrix<T>) -> Self::Output {
        self + &(-rhs)
    }
}

impl<T: Scalar> Mul for &Matrix<T> {
    type Output = Matrix<T>;
    fn mul(self, rhs: &Matrix<T>) -> Self::Output {
        gemm(self, rhs)
    }
}

impl<T: Scalar> MulAssign for Matrix<T> {
    fn mul_assign(&mut self, rhs: Matrix<T>) {
        let new = gemm(&self, &rhs);
        *self = new;
    }
}

// Display

impl<T> fmt::Display for Matrix<T>
where
    T: Scalar + fmt::Display + Sized,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.rows {
            for col in 0..self.cols {
                fmt::Display::fmt(&self.data[self.cols * row + col], f)?;
                if col < self.cols - 1 {
                    write!(f, " ")?;
                }
            }
            if row < self.rows - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let m = Matrix::<i64>::from_iterator(0..9, 3, 3);
        let m2 = &m + &m;

        assert_eq!(m2[(0, 0)], 0);
        assert_eq!(m2[(1, 1)], 4 + 4);
        assert_eq!(m2[(2, 2)], 8 + 8);
    }

    #[test]
    fn test_mul() {
        let m = Matrix::<i64>::from_iterator(0..9, 3, 3);
        let m2 = &m * &m;

        assert_eq!(m2[(0, 0)], 0 + 1 * 3 + 2 * 6);
    }

    #[test]
    fn test_display() {
        let m = Matrix::<i64>::from_iterator(0..9, 3, 3);

        let str = format!("{}", m);

        assert_eq!(str, "0 1 2\n3 4 5\n6 7 8");
    }
}
