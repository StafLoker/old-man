//! The `oml` crate: the style linter for the old-man rules. `lang` knows the grammars, `checks` judge a file, `scan` runs them over files, `config` and `cli` read the settings and the arguments.

pub mod checks;
pub mod cli;
pub mod config;
pub mod error;
pub mod finding;
pub mod lang;
pub mod scan;
