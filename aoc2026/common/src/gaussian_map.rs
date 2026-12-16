use std::{
    fmt::{Debug, Display, Write as _},
    hash::Hash,
};

use itertools::Itertools;
use rustc_hash::FxHashMap;
use thiserror::Error;

#[derive(Error, Debug, PartialEq, Eq)]
pub enum GaussianError {
    #[error("inconsistent, conflicting constraints")]
    Inconsistent,
}

#[derive(Error, Debug, PartialEq, Eq)]
pub enum SolveError {
    #[error("DimensionMismatch")]
    DimensionMismatch,
    #[error("NonFiniteValue")]
    NonFiniteValue,
    #[error("Inconsistent")]
    Inconsistent,
    #[error("Underdetermined")]
    Underdetermined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarType {
    /// The variable uses a default value
    Free,
    /// The variable depends on some free variables. The returned value is based on the value assigned to those free variables.
    Pivot,
    /// The variable has a unique value. It is independent of any free variable.
    Unique,
}

#[derive(Debug, Clone, Copy)]
pub struct VarValue<const N: usize> {
    pub val: [f64; N],
    pub status: VarType,
}

#[derive(Debug, Clone, Copy, Default)]
struct SparseCell {
    col: usize,
    val: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Gaussian<T, const N: usize> {
    vars: FxHashMap<T, usize>,
    // Vec of rows (sparse vec of columns)
    matrix: Vec<Vec<SparseCell>>,
    constants: Vec<[f64; N]>,
}

impl<T: Default, const N: usize> Gaussian<T, N> {
    pub fn new() -> Self {
        Self::default()
    }
}

impl<T, const N: usize> Gaussian<T, N> {
    unsafe fn get_row_col(&self, row: usize, col: usize) -> f64 {
        let row = unsafe { self.matrix.get_unchecked(row) };
        Self::get_col(row, col)
    }

    fn get_col(row: &Vec<SparseCell>, col: usize) -> f64 {
        row.binary_search_by_key(&col, |cell| cell.col)
            .map(|index| row[index].val)
            .unwrap_or(0.0)
    }
}

impl<T, const N: usize> Gaussian<T, N>
where
    T: Eq + Hash,
{
    pub fn add_variables(&mut self, vars: impl IntoIterator<Item = T>) -> &mut Self {
        vars.into_iter().for_each(|name| {
            self.add_var(name);
        });

        self
    }
    pub fn add_constraint(
        &mut self,
        terms: impl IntoIterator<Item = (T, f64)>,
        constants: &[f64; N],
    ) -> &mut Self {
        let terms = terms.into_iter();
        let terms_len_hint = terms.size_hint().0;
        let constraint = terms
            .map(|(name, value)| {
                let index = self.add_var(name);
                (index, value)
            })
            .fold(Vec::with_capacity(terms_len_hint), |mut vec, (col, val)| {
                vec.push(SparseCell { col, val });
                vec
            });
        self.matrix.push(constraint);
        self.constants.push(constants.to_owned());
        self
    }

    fn add_var(&mut self, name: T) -> usize {
        let next_index = self.vars.len();
        *self.vars.entry(name).or_insert(next_index)
    }
}

impl<T, const N: usize> Gaussian<T, N>
where
    T: Eq + Hash + Clone,
    T: Debug + Sized + Display, // temporary, while printing the result instead of returning it
{
    pub fn solve(&mut self) -> Result<FxHashMap<T, VarValue<N>>, GaussianError> {
        let rows = self.matrix.len();
        let var_columns = self.vars.len();
        let cst_columns = N;

        // Ok only for comparing to zero and for our typical usage.
        // One might want a better option? Or switch to `num::Rational64` instead
        // of f64 (though it is much slower, a bench went from 5ms to 16)?
        const EPSILON_FOR_ZERO: f64 = f64::EPSILON * 100.0;

        let mut pivot_row = 0;
        let mut pivot_col = 0;
        while pivot_col < var_columns {
            let Some(row_i_max) = (pivot_row..rows)
                .map(|i| (i, unsafe { self.get_row_col(i, pivot_col).abs() }))
                .max_by(|(_, a), (_, b)| a.total_cmp(b))
                .map(|(i, _)| i)
            else {
                break;
            };

            // Since we are going to swap `row_i_max` and `pivot_row` afterwards,
            // `row_i_max` is currently the pivot row. So use that to pre-fetch
            // the pivot value.
            let pivot_val = unsafe { self.get_row_col(row_i_max, pivot_col) };
            if pivot_val.abs() < EPSILON_FOR_ZERO {
                pivot_col += 1;
                continue;
            }

            self.matrix.swap(pivot_row, row_i_max);
            self.constants.swap(pivot_row, row_i_max);

            // Scale the pivot row to have a `1.0` on the pivot column (if it's not already)
            if (pivot_val.abs() - 1.0) >= EPSILON_FOR_ZERO {
                let pivot_row_vec = unsafe { self.matrix.get_unchecked_mut(pivot_row) };
                for col in pivot_row_vec.iter_mut() {
                    col.val /= pivot_val;
                }
            }
            for col in 0..cst_columns {
                self.constants[pivot_row][col] /= pivot_val;
            }

            for row_i in 0..rows {
                let (pivot_row_vec, row) = unsafe {
                    if row_i < pivot_row {
                        let (lhs, rhs) = self.matrix.split_at_mut_unchecked(pivot_row);
                        (rhs.get_unchecked(0), lhs.get_unchecked_mut(row_i))
                    } else if row_i > pivot_row {
                        let (lhs, rhs) = self.matrix.split_at_mut_unchecked(row_i);
                        (lhs.get_unchecked(pivot_row), rhs.get_unchecked_mut(0))
                    } else {
                        continue;
                    }
                };

                let coef = Self::get_col(row, pivot_col);
                if coef.abs() < EPSILON_FOR_ZERO {
                    // we already have a zero, skip the computation (and avoid a div-by-0 error)
                    continue;
                }

                {
                    let mut col_raw_index = row
                        .binary_search_by_key(&pivot_col, |cell| cell.col)
                        .map_or_else(|i| i, |i| i);
                    for col in pivot_col..var_columns {
                        let pivot_row_col_val = Self::get_col(pivot_row_vec, col);
                        let maybe_cell = row.get_mut(col_raw_index);

                        // If the pivot val is 0, nothing to do
                        if pivot_row_col_val.abs() < EPSILON_FOR_ZERO {
                            // If the current cell is the expected column, we need to skip it now, otherwise, it may
                            // contain the next cell
                            if maybe_cell.is_some_and(|cell| cell.col == col) {
                                col_raw_index += 1;
                            };
                            continue;
                        }
                        // Get the cell, inserting it if necessary (no more cells, or wrong column index)
                        let cell = if let Some(cell) = maybe_cell
                            && cell.col == col
                        {
                            cell
                        } else {
                            // Since we checked that `coef` and `pivot_row_col_val` are non-zero, and since the current
                            // cell is 0 (since it's non-existent), we can guarantee new value will be non-zero and thus
                            // will need to be inserted.
                            row.insert_mut(col_raw_index, SparseCell { col, val: 0.0 })
                        };

                        // Compute the new value
                        cell.val -= coef * pivot_row_col_val;

                        // Go to the next cell, deleting current one if it's now zero
                        if cell.val.abs() < EPSILON_FOR_ZERO {
                            row.remove(col_raw_index);
                        } else {
                            col_raw_index += 1;
                        }
                    }
                }
                for col in 0..cst_columns {
                    self.constants[row_i][col] -= coef * self.constants[pivot_row][col];
                }
            }
            pivot_row += 1;
            pivot_col += 1;
        }

        // Check for consistency: any extra rows should be all zeros
        (pivot_row..rows)
            .all(|row| {
                self.matrix[row]
                    .iter()
                    .all(|cell| cell.val.abs() < EPSILON_FOR_ZERO)
                    && self.constants[row]
                        .iter()
                        .all(|val| val.abs() < EPSILON_FOR_ZERO)
            })
            .ok_or(GaussianError::Inconsistent)?;

        // Build the solution.
        // Assumes all variables are fee (as they won't show in the matrix storage),
        // and correct it as well scan the matrix if not.
        let mut var = vec![
            VarValue {
                val: [0.0; N],
                status: VarType::Free
            };
            self.vars.len()
        ];
        self.matrix
            .iter()
            .enumerate()
            .rev()
            .for_each(|(row_i, row)| {
                let mut row_iter = row.iter();
                let Some(cell) = row_iter.next() else {
                    return;
                };
                let mut val = self.constants[row_i];

                // No more columns => no dependencies => unique variable
                if row_iter.len() == 0 {
                    var[cell.col] = VarValue {
                        val,
                        status: VarType::Unique,
                    };
                    return;
                }

                // More than one column => it's a pivot variable with dependencies
                row_iter.for_each(|dep_cell| {
                    for i in 0..N {
                        val[i] -= dep_cell.val * var[dep_cell.col].val[i];
                    }
                });
                for i in 0..N {
                    val[i] /= cell.val;
                }
                var[cell.col] = VarValue {
                    val,
                    status: VarType::Pivot,
                };
            });
        let map = self
            .vars
            .iter()
            .map(|(name, index)| (name.clone(), var[*index]))
            .collect();
        Ok(map)
    }
}

impl<T, const N: usize> std::fmt::Display for Gaussian<T, N>
where
    T: Display + Sized,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut vars = self.vars.iter().collect::<Vec<_>>();
        vars.sort_by_key(|(_, index)| *index);
        let vars = vars
            .into_iter()
            .map(|(name, _)| format!("{:>8}", name))
            .intersperse(format!(", "))
            .collect::<String>();

        let mut matrix = String::from("[\n");
        for (row_i, row) in self.matrix.iter().enumerate() {
            matrix.push_str(" [");
            write!(&mut matrix, "{:>8.2}", Self::get_col(row, 0))?;
            for col_i in 1..self.vars.len() {
                write!(&mut matrix, ",{:>8.2}", Self::get_col(row, col_i))?;
            }
            for cst_i in 0..N {
                write!(&mut matrix, ",{:>8.2}", self.constants[row_i][cst_i])?;
            }
            matrix.push_str("]\n");
        }
        matrix.push(']');

        writeln!(f, "vars:\n [{}]", &vars)?;
        writeln!(f, "matrix: {}", &matrix)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl PartialEq for SparseCell {
        fn eq(&self, other: &Self) -> bool {
            self.col == other.col && self.val.total_cmp(&other.val).is_eq()
        }
    }

    #[test]
    fn constraints() {
        let mut gaussian = Gaussian::new();
        gaussian
            .add_constraint([('a', 11.0), ('b', 12.0)], &[1.0])
            .add_constraint([('b', 22.0), ('c', 23.0)], &[2.0]);
        gaussian.add_variables(['d', 'e']);
        gaussian.add_constraint([('b', 32.0), ('f', 36.0)], &[3.0]);

        let mut vars = gaussian
            .vars
            .iter()
            .map(|(k, v)| (*k, *v))
            .collect::<Vec<_>>();
        vars.sort();

        println!("{gaussian}");

        assert_eq!(
            vars,
            vec![('a', 0), ('b', 1), ('c', 2), ('d', 3), ('e', 4), ('f', 5)]
        );

        assert_eq!(
            gaussian.matrix,
            vec![
                vec![
                    SparseCell { col: 0, val: 11.0 },
                    SparseCell { col: 1, val: 12.0 }
                ],
                vec![
                    SparseCell { col: 1, val: 22.0 },
                    SparseCell { col: 2, val: 23.0 }
                ],
                vec![
                    SparseCell { col: 1, val: 32.0 },
                    SparseCell { col: 5, val: 36.0 }
                ],
            ]
        );
    }

    #[test]
    fn solve1() {
        let mut gaussian = Gaussian::new();
        gaussian.add_variables(['x', 'y', 'z']);
        gaussian
            .add_constraint([('x', 2.0), ('y', 1.0), ('z', -1.0)], &[8.0])
            .add_constraint([('x', -3.0), ('y', -1.0), ('z', 2.0)], &[-11.0])
            .add_constraint([('x', -2.0), ('y', 1.0), ('z', 2.0)], &[-3.0]);
        eprintln!("{:?}", gaussian.solve());
    }

    #[test]
    fn solve2() {
        let mut gaussian = Gaussian::new();
        gaussian.add_variables(['x', 'y', 'z']);
        gaussian
            .add_constraint([('x', 1.0), ('y', 3.0), ('z', 1.0)], &[9.0])
            .add_constraint([('x', 1.0), ('y', 1.0), ('z', -1.0)], &[1.0])
            .add_constraint([('x', 3.0), ('y', 11.0), ('z', 5.0)], &[35.0]);
        eprintln!("{:?}", gaussian.solve());
    }

    #[test]
    fn solve3() {
        let mut gaussian = Gaussian::new();
        gaussian.add_variables(['x', 'y', 'z']);
        gaussian
            .add_constraint([('x', 1.0), ('y', 1.0), ('z', 1.0)], &[6.0])
            .add_constraint([('x', 2.0), ('y', 1.0), ('z', 1.0)], &[14.0])
            .add_constraint([('x', 1.0), ('y', 2.0), ('z', 3.0)], &[14.0]);
        eprintln!("{:?}", gaussian.solve());
    }

    #[test]
    fn solve4() {
        let mut gaussian = Gaussian::new();
        gaussian
            .add_constraint([('x', 1.0), ('y', -1.0)], &[0.0])
            .add_constraint([('x', 2.0), ('y', -2.0)], &[0.0])
            .add_constraint([('u', 2.0), ('v', -1.0)], &[0.0])
            .add_constraint([('u', 4.0), ('v', -2.0)], &[0.0]);
        eprintln!("{:?}", gaussian.solve());
    }

    #[test]
    fn inconsistent() {
        let mut gaussian = Gaussian::new();
        gaussian
            .add_constraint([('x', 1.0), ('y', -1.0)], &[2.0])
            .add_constraint([('x', 1.0), ('y', -1.0)], &[1.0]);
        assert_eq!(gaussian.solve().unwrap_err(), GaussianError::Inconsistent);
    }

    #[test]
    fn no_enough_constraints() {
        let mut gaussian = Gaussian::new();
        gaussian
            .add_constraint([('x', 1.0), ('y', -1.0)], &[0.0])
            .add_constraint([('x', 2.0), ('z', -2.0)], &[0.0]);

        let solution = gaussian.solve().unwrap();
        let str = format!("{solution:?}").to_string();
        let expected = "{'x': VarValue { val: [0.0], status: Pivot }, 'z': VarValue { val: [0.0], status: Free }, 'y': VarValue { val: [0.0], status: Pivot }}";
        assert_eq!(str, expected);
    }

    #[test]
    fn many_consistent_constraint() {
        let mut gaussian = Gaussian::new();
        gaussian
            .add_constraint([('x', 1.0), ('y', -1.0)], &[1.0])
            .add_constraint([('x', 2.0), ('y', -2.0)], &[2.0])
            .add_constraint([('x', 3.0), ('y', -3.0)], &[3.0])
            .add_constraint([('x', 4.0), ('y', -4.0)], &[4.0]);

        assert!(gaussian.solve().is_ok());
    }

    #[test]
    fn many_inconsistent_constraints() {
        let mut gaussian = Gaussian::new();
        gaussian
            .add_constraint([('x', 1.0), ('y', -1.0)], &[1.0])
            .add_constraint([('x', 2.0), ('y', -2.0)], &[4.0])
            .add_constraint([('x', 3.0), ('y', -3.0)], &[3.0])
            .add_constraint([('x', 4.0), ('y', -4.0)], &[7.0]);

        assert_eq!(gaussian.solve().unwrap_err(), GaussianError::Inconsistent);
    }
}
