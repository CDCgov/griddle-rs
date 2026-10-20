//! Utilities for building parameter grids with owned experiments.
//!
//! [`Experiment`] supports concatenation and Cartesian multiplication. The
//! [`product`] attribute generates constituent parameter structs, conversions,
//! and canonical multiplication implementations from a flat product struct.
//!
//! # Usage guide
//!
//! A product declaration names the final flat parameter struct. Each
//! `#[factor(Name)]` marker starts a constituent group; subsequent fields belong
//! to that group until the next marker:
//!
//! ```text
//! #[product]
//! struct Parameters {
//!     #[factor(R0)]
//!     r0: f64,
//!     #[factor(Fixed)]
//!     population_size: usize,
//!     simulation_duration: f64,
//! }
//! ```
//!
//! This generates `R0`, `Fixed`, and `Parameters`, together with the
//! conversions needed to flatten products into `Parameters`.
//!
//! ## Constructing experiments
//!
//! Use `Experiment::from` or `.into()` for values that are already structs:
//!
//! ```text
//! let fixed: Experiment<Fixed> = vec![Fixed {
//!     population_size: 1,
//!     simulation_duration: 100.0,
//! }]
//! .into();
//! ```
//!
//! One-field generated constituents additionally support `from_values`:
//!
//! ```text
//! let r0s = Experiment::<R0>::from_values(vec![0.9, 1.0, 1.1]);
//! ```
//!
//! ## Combining experiments
//!
//! `+` forms a union and requires both experiments to have the same element
//! type. `*` forms a Cartesian product and produces a canonical internal
//! `Product<...>` value ordered by the constituent declaration order.
//!
//! Products can be built in stages. Use `map_into()` to convert an intermediate
//! product into a generated struct while preserving the `Experiment` wrapper:
//!
//! ```text
//! let interventions: Experiment<Intervention> =
//!     (start_times * efficacies).map_into();
//! ```
//!
//! `map()` performs an arbitrary value transformation. At the application
//! boundary, `into_inner()` returns the underlying `Vec`; callers can instead
//! consume `into_iter()` directly.
//!
//! Complete executable examples are available in `examples/basic.rs` and
//! `examples/intervention.rs`.

use std::ops::{Add, AddAssign, Mul};

pub use griddler_macros::product;

#[derive(Clone, Debug, PartialEq)]
pub struct Experiment<T>(Vec<T>);

/// Internal canonical representation of a product of constituents.
#[derive(Clone, Debug, PartialEq)]
pub struct Product<T>(pub T);

/// A constituent and the values from which it can be constructed.
pub trait Factor {
    type Input;

    fn from_input(input: Self::Input) -> Self;
}

/// Describes how two constituent values form a canonical product value.
#[doc(hidden)]
pub trait ProductCombine<Rhs> {
    type Output;

    fn combine(lhs: Self, rhs: Rhs) -> Self::Output;
}

impl<T> Experiment<T> {
    pub fn new(specs: Vec<T>) -> Self {
        Self(specs)
    }
    pub fn into_inner(self) -> Vec<T> {
        self.0
    }
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Maps each experiment value while preserving the experiment wrapper.
    pub fn map<U, F>(self, f: F) -> Experiment<U>
    where
        F: FnMut(T) -> U,
    {
        self.into_iter().map(f).collect()
    }

    /// Converts each experiment value using its `From` implementation.
    pub fn map_into<U>(self) -> Experiment<U>
    where
        U: From<T>,
    {
        self.map(Into::into)
    }
}

impl<F> Experiment<F>
where
    F: Factor,
{
    /// Constructs an experiment by converting scalar values into a
    /// one-field constituent struct.
    pub fn from_values(values: Vec<F::Input>) -> Self {
        Self::new(values.into_iter().map(F::from_input).collect())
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
    type Output = Self;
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

impl<T> Experiment<T> {
    #[doc(hidden)]
    pub fn cartesian_product<U, V, F>(self, rhs: Experiment<U>, mut combine: F) -> Experiment<V>
    where
        T: Clone,
        U: Clone,
        F: FnMut(T, U) -> V,
    {
        let specs = self
            .0
            .into_iter()
            .flat_map(|left| {
                rhs.0
                    .iter()
                    .cloned()
                    .map(move |right| (left.clone(), right))
            })
            .map(|(left, right)| combine(left, right))
            .collect();
        Experiment::new(specs)
    }
}

impl<T, U> Mul<Experiment<U>> for Experiment<T>
where
    T: Clone + ProductCombine<U>,
    U: Clone,
{
    type Output = Experiment<<T as ProductCombine<U>>::Output>;

    fn mul(self, rhs: Experiment<U>) -> Self::Output {
        self.cartesian_product(rhs, T::combine)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let e1 = Experiment::new(vec![0, 1]);
        let e2 = Experiment::new(vec![2, 3]);
        assert_eq!((e1 + e2).into_inner(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn cartesian_product() {
        let e1 = Experiment::new(vec![0, 1]);
        let e2 = Experiment::new(vec![2, 3]);
        assert_eq!(
            e1.cartesian_product(e2, |a, b| (a, b)).into_inner(),
            vec![(0, 2), (0, 3), (1, 2), (1, 3)]
        );
    }
}
