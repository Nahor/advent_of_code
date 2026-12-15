use std::{
    fmt::{Debug, Display},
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

#[derive(Clone, Default)]
pub struct Gaussian<T, const N: usize> {
    vars: FxHashMap<T, usize>,
    matrix: Vec<Vec<f64>>,
    constants: Vec<[f64; N]>,
}

impl<T: Default, const N: usize> Gaussian<T, N> {
    pub fn new() -> Self {
        Self::default()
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
        let constraint = terms
            .into_iter()
            .map(|(name, value)| {
                let index = self.add_var(name);
                (index, value)
            })
            .fold(vec![], |mut vec, (i, value)| {
                vec.resize(vec.len().max(i + 1), 0.0);
                vec[i] = value;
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

        // Ensure all the rows have the right amount of columns.
        // This simplifies the rest of the code. The matrix should be small
        // enough to not be prohibitively expansive (if it is, require the
        // the variables to be declared before adding the constraints, to know
        // the length of added rows).
        (0..rows).for_each(|i| {
            self.matrix[i].resize(var_columns, 0.0);
        });

        // Ok only for comparing to zero and for our typical usage.
        // One might want a better option? Or switch to `num::Rational64` instead
        // of f64 (though it is much slower, a bench went from 5ms to 16)?
        const EPSILON_FOR_ZERO: f64 = f64::EPSILON * 100.0;

        let mut pivot_row = 0;
        let mut pivot_col = 0;
        while pivot_col < var_columns {
            let Some(row_i_max) = (pivot_row..rows)
                .map(|i| (i, self.matrix[i][pivot_col].abs()))
                .max_by(|(_, a), (_, b)| a.total_cmp(b))
                .map(|(i, _)| i)
            else {
                break;
            };

            if self.matrix[row_i_max][pivot_col].abs() < EPSILON_FOR_ZERO {
                pivot_col += 1;
                continue;
            }

            self.matrix.swap(pivot_row, row_i_max);
            self.constants.swap(pivot_row, row_i_max);

            // Scale the pivot row to have a `1.0` on the pivot column
            let pivot_val = self.matrix[pivot_row][pivot_col];
            for col in pivot_col..var_columns {
                self.matrix[pivot_row][col] /= pivot_val;
            }
            for col in 0..cst_columns {
                self.constants[pivot_row][col] /= pivot_val;
            }

            for row in 0..rows {
                if row == pivot_row {
                    // already processed (and we don't want a 0 either)
                    continue;
                }

                let coef = self.matrix[row][pivot_col];
                if coef.abs() < EPSILON_FOR_ZERO {
                    // we already have a zero, skip the computation (and avoid a div-by-0 error)
                    continue;
                }

                for col in pivot_col..var_columns {
                    self.matrix[row][col] -= coef * self.matrix[pivot_row][col];
                }
                for col in 0..cst_columns {
                    self.constants[row][col] -= coef * self.constants[pivot_row][col];
                }
            }
            pivot_row += 1;
            pivot_col += 1;
        }

        // Check for consistency: any extra rows should be all zeros
        (pivot_row..rows).try_for_each(|row| {
            self.matrix[row].iter().try_for_each(|val| {
                (val.abs() < EPSILON_FOR_ZERO).ok_or(GaussianError::Inconsistent)
            })?;
            self.constants[row].iter().try_for_each(|val| {
                (val.abs() < EPSILON_FOR_ZERO).ok_or(GaussianError::Inconsistent)
            })?;
            Ok(())
        })?;

        let mut var = vec![
            VarValue {
                val: [0.0; N],
                status: VarType::Free
            };
            self.vars.len()
        ];
        self.matrix.iter().enumerate().for_each(|(row_i, row)| {
            let Some((pivot_col, col_value)) = row
                .iter()
                .copied()
                .enumerate()
                .find(|(_, v)| v.abs() >= EPSILON_FOR_ZERO)
            else {
                return;
            };
            let mut val = self.constants[row_i];
            let mut status = VarType::Unique;
            ((pivot_col + 1)..var_columns).for_each(|col| {
                let coeff = row[col];
                if coeff.abs() < EPSILON_FOR_ZERO {
                    return;
                }
                for i in 0..N {
                    let rhs = var[pivot_col];
                    val[i] -= coeff * rhs.val[i];
                    if rhs.status != VarType::Unique {
                        status = VarType::Pivot;
                    }
                }
            });
            for i in 0..N {
                val[i] /= col_value;
            }
            var[pivot_col] = VarValue { val, status };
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
        matrix.extend(self.matrix.iter().enumerate().flat_map(|(row_i, row)| {
            [format!(" [")]
                .into_iter()
                .chain(
                    row.iter()
                        .copied()
                        .chain(std::iter::repeat(0.0).take(self.vars.len() - row.len()))
                        .chain(self.constants[row_i].iter().copied())
                        .map(|v| format!("{:>8.2}", v))
                        .intersperse(format!(", ")),
                )
                .chain([format!("]\n")])
        }));
        matrix.push(']');

        writeln!(f, "vars:\n [{}]", &vars)?;
        writeln!(f, "matrix: {}", &matrix)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                vec![11.0, 12.0],
                vec![0.0, 22.0, 23.0],
                vec![0.0, 32.0, 0.0, 0.0, 0.0, 36.0],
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
