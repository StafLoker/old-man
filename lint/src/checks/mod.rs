//! The checks. Every check module has the same shape: its private id constants, `pub const CHECKS`
//! with the ids it reports (the ones `disable` takes), the `DEFAULT_*` of its parameters, its entry point (`check`), then its
//! helpers. A new one is also a row of the table in `catalog.rs` and a call in `scan/run.rs`; a test
//! compares the rows with the `CHECKS` of every module.

mod catalog;
pub mod complexity;
pub mod duplication;
pub mod order;
pub mod shape;
pub mod style;

pub use catalog::{CHECKS, CheckInfo, Scope, find};
