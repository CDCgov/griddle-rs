//! Utilities for building replayable, lazy parameter grids.
//!
//! `Experiment<T>` stores a plan that produces a fresh iterator whenever it is
//! evaluated. Concatenation, Cartesian products, and transformations compose
//! those plans without materializing intermediate results.
//!
//! # Examples
//!
//! ```
//! use griddler::{struct_product, Experiment};
//!
//! struct_product! {
//!     #[derive(Clone)]
//!     struct A { a1: usize, a2: usize }
//!     #[derive(Clone)]
//!     struct B { b: f64 }
//!     #[derive(Clone)]
//!     struct C { c: String }
//!     pub product P;
//! }
//!
//! fn get_param_sets() -> Experiment<P> {
//!     let product =
//!         Experiment::from_one(A { a1: 0, a2: 1 })
//!             * Experiment::from_one(B { b: 2.0 })
//!             * Experiment::from_one(C { c: String::from("three") });
//!
//!     P::from(product)
//! }
//!
//! fn dispatch_param_sets() {
//!     for parameter_set in get_param_sets() {
//!         drop(parameter_set);
//!     }
//! }
//!
//! fn collect_param_sets() -> Vec<P> {
//!     get_param_sets().collect()
//! }
//! ```
use std::{
    fmt,
    ops::{Add, Mul},
    sync::Arc,
};

pub use griddler_macros::struct_product;

extern crate self as griddler;

type Plan<T> = dyn Fn() -> Box<dyn Iterator<Item = T> + Send> + Send + Sync;

struct VecExperimentIter<T> {
    specs: Arc<Vec<T>>,
    index: usize,
}

impl<T: Clone> Iterator for VecExperimentIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let spec = self.specs.get(self.index)?.clone();
        self.index += 1;
        Some(spec)
    }
}

/// A replayable, lazy plan for producing specifications.
///
/// Each call to [`Experiment::iter`] produces a fresh iterator. Operations on
/// experiments compose plans and defer producing values until an iterator is
/// consumed.
pub struct Experiment<T> {
    plan: Arc<Plan<T>>,
}

impl<T> Clone for Experiment<T> {
    fn clone(&self) -> Self {
        Self {
            plan: Arc::clone(&self.plan),
        }
    }
}

impl<T> fmt::Debug for Experiment<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Experiment").finish_non_exhaustive()
    }
}

impl<T: 'static> Experiment<T> {
    fn from_plan(
        plan: impl Fn() -> Box<dyn Iterator<Item = T> + Send> + Send + Sync + 'static,
    ) -> Self {
        Self {
            plan: Arc::new(plan),
        }
    }

    /// Creates a singleton experiment containing exactly one specification.
    pub fn from_one(spec: T) -> Self
    where
        T: Clone + Send + Sync,
    {
        Self::from(vec![spec])
    }

    /// Produces a fresh iterator for this experiment.
    pub fn iter(&self) -> Box<dyn Iterator<Item = T> + Send> {
        (self.plan)()
    }

    /// Lazily transforms each specification in the experiment.
    pub fn map<U: 'static>(
        self,
        transform: impl Fn(T) -> U + Send + Sync + 'static,
    ) -> Experiment<U> {
        let source = self;
        let transform = Arc::new(transform);

        Experiment::from_plan(move || {
            let transform = Arc::clone(&transform);
            Box::new(source.iter().map(move |spec| transform(spec)))
        })
    }

    /// Materializes this experiment into a collection.
    pub fn collect<C>(self) -> C
    where
        C: FromIterator<T>,
    {
        self.into_iter().collect()
    }
}

impl<T: Clone + Send + Sync + 'static> From<Vec<T>> for Experiment<T> {
    /// Creates an experiment backed by the provided specifications.
    fn from(specs: Vec<T>) -> Self {
        let specs = Arc::new(specs);
        Self::from_plan(move || {
            Box::new(VecExperimentIter {
                specs: Arc::clone(&specs),
                index: 0,
            })
        })
    }
}

impl<T: 'static> IntoIterator for Experiment<T> {
    type Item = T;
    type IntoIter = Box<dyn Iterator<Item = T> + Send>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T: 'static> IntoIterator for &Experiment<T> {
    type Item = T;
    type IntoIter = Box<dyn Iterator<Item = T> + Send>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T: 'static> Add for Experiment<T> {
    type Output = Self;

    /// Lazily concatenates two experiments.
    fn add(self, rhs: Self) -> Self::Output {
        Self::from_plan(move || Box::new(self.iter().chain(rhs.iter())))
    }
}

impl<T: Clone + Send + 'static, U: 'static> Mul<Experiment<U>> for Experiment<T> {
    /// Use [`struct_product`] to convert the product into a named struct.
    type Output = Experiment<(T, U)>;

    /// Lazily computes the Cartesian product of two experiments.
    fn mul(self, rhs: Experiment<U>) -> Self::Output {
        Experiment::from_plan(move || {
            let rhs = rhs.clone();
            Box::new(
                self.iter()
                    .flat_map(move |left| rhs.iter().map(move |right| (left.clone(), right))),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use super::*;

    #[test]
    fn addition_is_lazy_and_preserves_order() {
        let clone_count = Arc::new(AtomicUsize::new(0));
        let source = Experiment::from(vec![CloneCounter(Arc::clone(&clone_count))]);
        let combined = source.clone() + source;

        assert_eq!(clone_count.load(Ordering::Relaxed), 0);

        let values: Vec<_> = combined
            .into_iter()
            .map(|counter| counter.value())
            .collect();
        assert_eq!(values, vec![0, 0]);
        assert_eq!(clone_count.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn multiplication_is_lazy_and_preserves_order() {
        let clone_count = Arc::new(AtomicUsize::new(0));
        let left = Experiment::from(vec![CloneCounter(Arc::clone(&clone_count))]);
        let right = Experiment::from(vec![1, 2]);
        let product = left * right;

        assert_eq!(clone_count.load(Ordering::Relaxed), 0);

        let values: Vec<_> = product
            .into_iter()
            .map(|(counter, right)| (counter.value(), right))
            .collect();
        assert_eq!(values, vec![(0, 1), (0, 2)]);
        assert_eq!(clone_count.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn multiplication_uses_left_then_right_order() {
        let product = Experiment::from(vec![0, 1]) * Experiment::from(vec![2, 3]);

        assert_eq!(
            product.into_iter().collect::<Vec<_>>(),
            vec![(0, 2), (0, 3), (1, 2), (1, 3)]
        );
    }

    #[test]
    fn experiments_are_replayable() {
        let experiment = Experiment::from(vec![7, 8]).map(|value| value * 2);

        assert_eq!(experiment.iter().collect::<Vec<_>>(), vec![14, 16]);
        assert_eq!(experiment.iter().collect::<Vec<_>>(), vec![14, 16]);
    }

    #[test]
    fn vector_sources_clone_only_yielded_values() {
        let clone_count = Arc::new(AtomicUsize::new(0));
        let experiment = Experiment::from(vec![
            CloneCounter(Arc::clone(&clone_count)),
            CloneCounter(Arc::clone(&clone_count)),
        ]);

        let values: Vec<_> = experiment.iter().take(1).collect();

        assert_eq!(values.len(), 1);
        assert_eq!(clone_count.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn collect_materializes_at_the_call_site() {
        let values: Vec<_> = Experiment::from(vec![1, 2]).collect();

        assert_eq!(values, vec![1, 2]);
    }

    #[derive(Debug)]
    struct CloneCounter(Arc<AtomicUsize>);

    impl CloneCounter {
        fn value(&self) -> usize {
            0
        }
    }

    impl Clone for CloneCounter {
        fn clone(&self) -> Self {
            self.0.fetch_add(1, Ordering::Relaxed);
            Self(Arc::clone(&self.0))
        }
    }

    #[test]
    fn experiments_are_send_and_sync() {
        fn assert_send_and_sync<T: Send + Sync>() {}

        assert_send_and_sync::<Experiment<usize>>();
    }
}
