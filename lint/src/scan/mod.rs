//! A run over files: the walk, the `oml-ignore` comments, baselines and the files git says changed.

pub mod baseline;
pub mod changed;
pub mod files;
mod run;
pub mod suppress;

pub use run::run;
