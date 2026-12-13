use num_traits::{NumCast, PrimInt, Signed};
use std::ops::{Div, Mul, Sub};

use crate::hash::FxHashMap;
use crate::math::gcd;
use crate::matrix::{Matrix, Scalar};
use crate::vector::Vector;

// Trait alias

pub trait LhsScalar: PrimInt + Signed + Scalar {}
impl<T: PrimInt + Signed + Scalar> LhsScalar for T {}

pub trait RhsScalar<Lhs>:
    Copy + Div<Lhs, Output = Self> + Mul<Lhs, Output = Self> + Sub<Output = Self>
{
    /// Returns the GCD of the RHS magnitudes, or zero for an all-zero RHS.
    fn gcd(&self) -> Lhs;
}

// GCD trait

impl<T: LhsScalar> RhsScalar<T> for T {
    fn gcd(&self) -> T {
        self.abs()
    }
}
impl<const N: usize, T: LhsScalar> RhsScalar<T> for Vector<N, T> {
    fn gcd(&self) -> T {
        let magnitude = self
            .iter()
            .map(|x| x.to_i128().unwrap().unsigned_abs())
            .fold(0, gcd);
        NumCast::from(magnitude).unwrap_or_else(T::min_value)
    }
}

// Type

#[derive(Debug, Clone)]
pub struct Equation<Lhs, Rhs> {
    coefs: FxHashMap<usize, Lhs>, // invariant: no zero members
    b: Rhs,
}

impl<Lhs: LhsScalar, Rhs: RhsScalar<Lhs>> Equation<Lhs, Rhs> {
    pub fn new(coefs: &[(usize, Lhs)], b: Rhs) -> Self {
        Self {
            coefs: coefs.iter().cloned().collect::<FxHashMap<_, _>>(),
            b,
        }
    }

    fn coef(&self, idx: usize) -> Option<Lhs> {
        self.coefs.get(&idx).cloned()
    }

    fn zero(&self) -> bool {
        self.coefs.is_empty()
    }

    fn leading(&self) -> (usize, Lhs) {
        let (k, v) = self.coefs.iter().min_by_key(|(k, _)| *k).unwrap();
        (*k, *v)
    }

    fn linear_combination(&mut self, self_coef: Lhs, rhs_coef: Lhs, rhs_eq: &Equation<Lhs, Rhs>) {
        for (_, val) in self.coefs.iter_mut() {
            *val *= self_coef;
        }
        for (idx, val) in rhs_eq.coefs.iter() {
            *self.coefs.entry(*idx).or_insert_with(Lhs::zero) -= *val * rhs_coef;
        }
        self.b = self.b * self_coef - rhs_eq.b * rhs_coef;

        self.normalize();
    }

    fn normalize(&mut self) {
        self.coefs.retain(|_, v| !v.is_zero());

        let magnitude = self
            .coefs
            .values()
            .copied()
            .chain(std::iter::once(self.b.gcd()))
            .map(|x| x.to_i128().unwrap().unsigned_abs())
            .fold(0, gcd);

        if magnitude > 1 {
            let gcd: Lhs = NumCast::from(magnitude).unwrap_or_else(Lhs::min_value);
            for (_, val) in self.coefs.iter_mut() {
                *val /= gcd;
            }
            self.b = self.b / gcd;
        }
    }
}

#[derive(Debug)]
pub struct LinearSystem<Lhs, Rhs> {
    pub equations: Vec<Equation<Lhs, Rhs>>,
}

impl<Lhs: LhsScalar, Rhs: RhsScalar<Lhs>> LinearSystem<Lhs, Rhs> {
    pub fn new() -> Self {
        Self {
            equations: Vec::new(),
        }
    }

    pub fn equations(&self) -> usize {
        self.equations.len()
    }

    pub fn vars(&self) -> usize {
        1 + self
            .equations
            .iter()
            .map(|eq| eq.coefs.keys().cloned().max())
            .flatten()
            .max()
            .unwrap()
    }

    pub fn as_matrix(&self) -> Matrix<Lhs> {
        let n = self.vars();
        let mut ret = Matrix::<Lhs>::zero(self.equations(), n);
        for (k, eq) in self.equations.iter().enumerate() {
            for (idx, coef) in eq.coefs.iter() {
                ret[(k, *idx)] = *coef;
            }
        }
        ret
    }
}

impl<Lhs, Rhs> FromIterator<Equation<Lhs, Rhs>> for LinearSystem<Lhs, Rhs> {
    fn from_iter<I: IntoIterator<Item = Equation<Lhs, Rhs>>>(iter: I) -> Self {
        LinearSystem {
            equations: iter.into_iter().collect(),
        }
    }
}

// Integer gaussian elimination to get reduced row echelon form
pub fn gaussian_elimination<Lhs: LhsScalar, Rhs: RhsScalar<Lhs>>(
    system: &mut LinearSystem<Lhs, Rhs>,
    reduced_row_echelon: bool,
) {
    let mut prow = 0usize;
    let mut pcol = 0usize;

    let m = system.equations();
    let n = system.vars();

    while prow < m && pcol < n {
        // find non-zero to swap in
        let maybe_pivot = system
            .equations
            .iter()
            .enumerate()
            .skip(prow)
            .filter_map(|(idx, item)| {
                item.coef(pcol)
                    .map(|val| (val.to_i128().unwrap().unsigned_abs(), idx))
            })
            .max_by_key(|&(abs_val, idx)| (abs_val, idx))
            .map(|(_, idx)| idx);

        if let Some(prow_swap) = maybe_pivot {
            system.equations.swap(prow, prow_swap);
            let peq = system.equations[prow].clone();

            let a_prow_pcol = peq.coef(pcol).unwrap();
            // eliminate variable at pcol
            let start = if reduced_row_echelon { 0 } else { prow + 1 };
            for k in start..m {
                if k == prow {
                    continue;
                }
                if let Some(a_k_pcol) = system.equations[k].coef(pcol) {
                    //  eq prow : 0 ... 0 a_prow_pcol  ...
                    //  eq k    : 0 ... 0 a_k_pcol     ...
                    //
                    // eq k  <- eq k * a_prow_pcol - eq prow * a_k_pcol
                    system.equations[k].linear_combination(a_prow_pcol, a_k_pcol, &peq);
                }
            }

            prow += 1;
            pcol += 1;
        } else {
            // try next column
            pcol += 1;
        }
    }
}

// Solve a linear system. Free variables are returned as 'None'.
pub fn solve_linear_system<Lhs: LhsScalar, Rhs: RhsScalar<Lhs>>(
    system: &mut LinearSystem<Lhs, Rhs>,
) -> Vec<Option<Rhs>> {
    gaussian_elimination(system, true);

    let mut ret: Vec<Option<Rhs>> = vec![None; system.vars()];

    for eq in system.equations.iter().rev() {
        if eq.zero() {
            continue;
        }

        let (lead_idx, lead_coef) = eq.leading();

        let maybe_other_coefs = &eq
            .coefs
            .iter()
            .filter(|(idx, _)| **idx != lead_idx)
            .try_fold(eq.b, |cur, (idx, idx_coef)| {
                ret[*idx].map(|idx_cal| cur - idx_cal * *idx_coef)
            });

        ret[lead_idx] = maybe_other_coefs.map(|x| x / lead_coef);
    }

    ret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple() {
        let mut system = LinearSystem {
            equations: vec![
                Equation {
                    coefs: FxHashMap::from_iter([(0, 2), (1, -1)]),
                    b: 5,
                },
                Equation {
                    coefs: FxHashMap::from_iter([(0, -1), (1, 2), (2, -1)]),
                    b: 6,
                },
                Equation {
                    coefs: FxHashMap::from_iter([(1, -1), (2, 2)]),
                    b: 7,
                },
            ],
        };

        gaussian_elimination(&mut system, false);

        let system_matrix = system.as_matrix();
        let expected_system_matrix = Matrix::<i64>::from_vals(&[2, -1, 0, 0, 3, -2, 0, 0, 2], 3, 3);
        assert_eq!(system_matrix, expected_system_matrix);
        assert_eq!(
            system.equations.iter().map(|eq| eq.b).collect::<Vec<_>>(),
            [5, 17, 19]
        );
    }

    #[test]
    fn test_skip() {
        let mut system = LinearSystem {
            equations: vec![
                Equation {
                    coefs: FxHashMap::from_iter([(0, 2)]),
                    b: 5,
                },
                Equation {
                    coefs: FxHashMap::from_iter([(2, 4)]),
                    b: 6,
                },
                Equation {
                    coefs: FxHashMap::from_iter([(6, 6)]),
                    b: 7,
                },
            ],
        };
        let pre = system.as_matrix();
        gaussian_elimination(&mut system, false);
        let post = system.as_matrix();
        assert_eq!(pre, post);
    }

    #[test]
    fn test_solve() {
        let mut system = LinearSystem {
            equations: vec![
                Equation {
                    coefs: FxHashMap::from_iter([(0, 1), (1, 1), (2, 1)]),
                    b: 6,
                },
                Equation {
                    coefs: FxHashMap::from_iter([(1, 1), (2, 1)]),
                    b: 5,
                },
                Equation {
                    coefs: FxHashMap::from_iter([(2, 2)]),
                    b: 6,
                },
            ],
        };
        let sol = solve_linear_system(&mut system);

        assert_eq!(sol, vec![Some(1), Some(2), Some(3)]);
    }
}
