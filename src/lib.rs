//! Utilities for building parameter grids with owned experiments.
//!
//! `Experiment<T>` wraps a vector and supports concatenation and Cartesian multiplication.
//! `struct_product!` is a macro for converting Cartesian-product tuples into "flat" structs.
//!
//! # Examples
//!
//! ```
//! use griddler::{struct_product, Experiment};
//!
//! struct_product! {
//!     #[derive(Clone)]
//!     struct A {
//!         a1: usize,
//!         a2: usize,
//!     }
//!     #[derive(Clone)]
//!     struct B {
//!         b: f64,
//!     }
//!     #[derive(Clone)]
//!     struct C {
//!         c: String,
//!     }
//!     pub product P;
//!     // the macro expands to: struct P { a1: usize, a2: usize, b: f64, c: String }
//!     // the macro implements: From<((A, B), C)> for P
//! }
//!
//! fn get_param_sets() -> Vec<P> {
//!     // multiplication produces a complicated, nested type
//!     let my_experiment: Experiment<((A, B), C)> = Experiment::from(vec![A { a1: 0, a2: 1 }])
//!         * Experiment::from(vec![B { b: 2.0 }])
//!         * Experiment::from(vec![C {
//!             c: String::from("three"),
//!         }]);
//!
//!     // convert the nested product type ((A, B), C) into P
//!     my_experiment.into_iter().map(P::from).collect()
//! }
//! ```
use std::ops::{Add, AddAssign, Mul};

pub use griddler_macros::struct_product;

/// An owned collection of specifications ("specs") that can be concatenated or
/// Cartesian-multiplied. The crucial trait implementations are
/// [Add](Experiment#impl-Add-for-Experiment\<T\>)
/// and [Mul](Experiment#impl-Mul-for-Experiment\<T,U\>).
#[derive(Clone, Debug, PartialEq)]
pub struct Experiment<T>(Vec<T>);

impl<T> Experiment<T> {
    /// Creates an experiment from its specs.
    pub fn new(specs: Vec<T>) -> Self {
        Self(specs)
    }

    /// Returns the contained vector of specs.
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }

    /// Borrows the specs as a slice.
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }

    /// Returns the number of specs.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns whether the experiment contains no specs.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<T> From<Vec<T>> for Experiment<T> {
    fn from(specs: Vec<T>) -> Self {
        Self::new(specs)
    }
}

impl<T> FromIterator<T> for Experiment<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<T> IntoIterator for Experiment<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T> IntoIterator for &'a Experiment<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut Experiment<T> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter_mut()
    }
}

impl<T> Extend<T> for Experiment<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.0.extend(iter);
    }
}

impl<T> Add for Experiment<T> {
    /// Note the output and inputs types are identical.
    type Output = Self;

    /// Add two experiments, consuming the right one.
    /// Note that only experiments of the same type can be added.
    fn add(mut self, rhs: Self) -> Self::Output {
        self.extend(rhs);
        self
    }
}

impl<T> AddAssign for Experiment<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.extend(rhs);
    }
}

impl<T, U> Mul<Experiment<U>> for Experiment<T>
where
    T: Clone,
    U: Clone,
{
    /// Note that the product consists of tuples of the original.
    /// Use [struct_product] to convert the tuples into a product struct.
    type Output = Experiment<(T, U)>;

    /// Cartesian product of two experiments, consuming both input experiments, usually of different types.
    fn mul(self, rhs: Experiment<U>) -> Self::Output {
        let specs = self
            .0
            .into_iter()
            .flat_map(|t| rhs.0.iter().cloned().map(move |u| (t.clone(), u)))
            .collect();
        Experiment::new(specs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        let e1 = Experiment::from(vec![0, 1]);
        let e2 = Experiment::from(vec![2, 3]);
        let e3 = e1 + e2;
        assert_eq!(e3.into_inner(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_mul() {
        let e1 = Experiment::from(vec![0, 1]);
        let e2 = Experiment::from(vec![2, 3]);
        let e3 = e1 * e2;
        let products: Vec<(i32, i32)> = e3.into_iter().collect();
        assert_eq!(products, vec![(0, 2), (0, 3), (1, 2), (1, 3)]);
    }
}
