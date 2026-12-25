//! The settings of a run: the `.oml.yml` file and the `Options` made from it.

mod file;
pub mod options;

pub use file::{CONFIG_FILE, default_options, load_options, options_from};
