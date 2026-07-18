//! Strategy traits to handle multiple implementation logics
//!
//! ## The`strategy` module
//!
//! This module defines traits and types to implement a customized strategy pattern
//! used to handle the algorithm logic implementation
//!
//! ## `ImplementationStrategy` trait
//!
//! Implement the `ImplementationStrategy` trait to create a strategy that computes the algorithm
//!
//! ## `Strategy` type
//!
//! The `Strategy` type provides static methods to run a strategy, with default or customized options
//!
//! The `StrategyRunner` is a convenience trait, that automatically implements a `strategy()`
//! method that runs `Strategy::execute_with_opts()` under the hood
//!
//! ## Example usage
//!
//! ```rust
//! use dijkstra_suite::{
//!     error::DijkstraError,
//!     graph::Graph,
//!     node::{NodeId, NodeWeight},
//!     path::Path,
//!     strategy::{ImplementationStrategy, Strategy}
//! };
//!
//! #[derive(Debug)]
//! struct TestStrategy {}
//!
//! impl ImplementationStrategy for TestStrategy {
//!     type Opts = ();
//!
//!     fn run<I: NodeId, W: NodeWeight>(
//!         graph: &Graph<I, W>,
//!         from: I,
//!         to: I,
//!         options: Self::Opts,
//!     ) -> Result<Path<I, W>, DijkstraError> {
//!         Ok(Path::default())
//!     }
//! }
//!
//! let path = Strategy::execute_with_opts::<TestStrategy, i32, i32>(&Graph::default(), 0, 99, ());
//!
//! assert_eq!(path.unwrap(), Path::default())
//! ```

use std::fmt::Debug;

use crate::{
    error::DijkstraError,
    graph::Graph,
    node::{NodeId, NodeWeight},
    path::Path,
};

pub trait ImplementationStrategy {
    type Opts: Debug + Default;

    fn run<I: NodeId, W: NodeWeight>(
        graph: &Graph<I, W>,
        from: I,
        to: I,
        options: Self::Opts,
    ) -> Result<Path<I, W>, DijkstraError> {
        Err(DijkstraError::StrategyError(format!(
            "Strategy not implemented\n[
  graph: {:?}
  from: {:?}
  to: {:?}
  opts: {:?}
]",
            graph, from, to, options
        )))
        // Err("Strategy not implemented".into())
    }
}

pub trait StrategyRunner {
    fn strategy<SelectedStrategy: ImplementationStrategy, I: NodeId, W: NodeWeight>(
        graph: &Graph<I, W>,
        from: I,
        to: I,
        options: SelectedStrategy::Opts,
    ) -> Result<Path<I, W>, DijkstraError> {
        Strategy::execute_with_opts::<SelectedStrategy, I, W>(graph, from, to, options)
    }
}

/// execute implementation strategies
///
/// ## `Strategy` type
///
/// The `Strategy` type provides static methods to run a strategy, with default or customized options
///
/// ### `execute()` method
///
/// This method runs a specific implementation strategy without specifiy any options,
/// the method automatically calls `SelectedStrategy::Opts::default()` under the hood
///
/// ### `execute_with_opts()` method
///
/// This method runs exactly as `execute()` with the only difference that you must also
/// specify the options for the choosen implementation strategy. Full control.
///
/// The `StrategyRunner` is a convenience trait, that automatically implements a `strategy()`
/// method that runs `Strategy::execute_with_opts()` under the hood
///
/// ## Example usage
///
/// ```rust
/// use dijkstra_suite::{
///     error::DijkstraError,
///     graph::Graph,
///     node::{NodeId, NodeWeight},
///     path::Path,
///     strategy::{ImplementationStrategy, Strategy}
/// };
///
/// #[derive(Debug)]
/// struct TestStrategy {}
///
/// impl ImplementationStrategy for TestStrategy {
///     type Opts = ();
///
///     fn run<I: NodeId, W: NodeWeight>(
///         graph: &Graph<I, W>,
///         from: I,
///         to: I,
///         options: Self::Opts,
///     ) -> Result<Path<I, W>, DijkstraError> {
///         Ok(Path::default())
///     }
/// }
///
/// let path = Strategy::execute::<TestStrategy, i32, i32>(&Graph::default(), 0, 99);
///
/// assert_eq!(path.unwrap(), Path::default());
///
/// let path = Strategy::execute_with_opts::<TestStrategy, i32, i32>(&Graph::default(), 0, 99, ());
///
/// assert_eq!(path.unwrap(), Path::default())
/// ```
#[derive(Debug)]
pub struct Strategy {}

impl Strategy {
    pub fn execute<SelectedStrategy: ImplementationStrategy, I: NodeId, W: NodeWeight>(
        graph: &Graph<I, W>,
        from: I,
        to: I,
    ) -> Result<Path<I, W>, DijkstraError> {
        SelectedStrategy::run(graph, from, to, SelectedStrategy::Opts::default())
        // Ok(())
    }

    pub fn execute_with_opts<SelectedStrategy: ImplementationStrategy, I: NodeId, W: NodeWeight>(
        graph: &Graph<I, W>,
        from: I,
        to: I,
        options: SelectedStrategy::Opts,
    ) -> Result<Path<I, W>, DijkstraError> {
        SelectedStrategy::run(graph, from, to, options)
        // Ok(())
    }
}

impl StrategyRunner for Strategy {}

pub trait LoadDataStrategy {
    type Opts: Debug + Default;
    type Source: Debug + Default;
    type Output: Debug + Default;

    fn run(source: Self::Source, options: Self::Opts) -> Result<Self::Output, DijkstraError> {
        Err(DijkstraError::DataLoadError(format!(
            "Load strategy not implemented\nsource: {:#?}\noptions: {:#?}",
            source, options,
        )))
    }
}

#[derive(Debug, Default)]
pub struct LoadStrategy {}

impl LoadStrategy {
    pub fn execute<SelectedStrategy: LoadDataStrategy>(
        source: SelectedStrategy::Source,
    ) -> Result<SelectedStrategy::Output, DijkstraError> {
        SelectedStrategy::run(source, SelectedStrategy::Opts::default())
    }

    pub fn execute_with_opts<SelectedStrategy: LoadDataStrategy>(
        source: SelectedStrategy::Source,
        options: SelectedStrategy::Opts,
    ) -> Result<SelectedStrategy::Output, DijkstraError> {
        SelectedStrategy::run(source, options)
    }
}

#[cfg(test)]
mod test {
    use crate::{
        error::DijkstraError,
        graph::Graph,
        path::Path,
        strategy::{ImplementationStrategy, LoadDataStrategy, LoadStrategy, StrategyRunner},
    };

    #[test]
    fn test_strategy() {
        #[derive(Debug)]
        struct TestStrategy {}

        impl ImplementationStrategy for TestStrategy {
            type Opts = ();

            // comment out below function to make the test fail
            // and print the error message
            fn run<I: crate::node::NodeId, W: crate::node::NodeWeight>(
                graph: &crate::graph::Graph<I, W>,
                from: I,
                to: I,
                options: Self::Opts,
            ) -> Result<crate::path::Path<I, W>, DijkstraError> {
                Ok(Path::default())
            }
        }

        #[derive(Debug)]
        struct TestRunner {}

        impl StrategyRunner for TestRunner {}

        let path = TestRunner::strategy::<TestStrategy, i32, i32>(&Graph::default(), 0, 99, ());

        if let Err(err_msg) = &path {
            println!("{}", err_msg.clone());
        }

        assert_eq!(path.unwrap(), Path::default())
    }

    #[test]
    fn test_load_strategy() {
        #[derive(Debug, Default)]
        struct BLADataStrategy {}

        impl LoadDataStrategy for BLADataStrategy {
            type Opts = ();
            type Source = String;
            type Output = String;

            fn run(source: String, options: ()) -> Result<String, DijkstraError> {
                Err(DijkstraError::DataLoadError(format!(
                    "BLA load strategy not implemented\nsource: {}",
                    source,
                )))
            }
        }

        let result = LoadStrategy::execute::<BLADataStrategy>("fucking BLA".into());
        println!("result: {:#?}", result);

        let source = "fucking BLA".to_string();
        let expected_result = Err(DijkstraError::DataLoadError(format!(
            "BLA load strategy not implemented\nsource: {}",
            source,
        )));

        // assert_eq!(4, 2);
        assert_eq!(result, expected_result)
    }
}
