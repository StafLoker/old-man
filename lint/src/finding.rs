use crate::lang::{self, N, ParsedFile};
use std::path::{Path, PathBuf};

/// One thing a check found, and where.
pub struct Finding {
    pub path: PathBuf,
    /// Counted from 1.
    pub line: usize,
    /// The id of the check, the same in every language (`nested-if`).
    pub check: String,
    /// The function or variable the finding is about; it identifies the finding when the message changes.
    pub symbol: Option<String>,
    pub message: String,
}

impl Finding {
    pub fn new(file: &ParsedFile, node: &N, check: &str, message: String) -> Finding {
        Finding::at(&file.path, node.start_pos().line() + 1, check, message)
    }

    /// A finding on a line that is not a syntax node, such as a comment.
    pub fn at(path: &Path, line: usize, check: &str, message: String) -> Finding {
        Finding {
            path: path.to_path_buf(),
            line,
            check: check.to_string(),
            symbol: None,
            message,
        }
    }

    /// Names the function or variable the finding is about.
    pub fn about(mut self, symbol: &str) -> Finding {
        self.symbol = Some(symbol.to_string());
        self
    }

    /// The id an `oml-ignore` comment accepts for this finding in its own language (`py-return-in-loop`).
    pub fn rule(&self) -> String {
        match lang::for_path(&self.path) {
            Some(known) => format!("{}-{}", known.prefix, self.check),
            None => self.check.clone(),
        }
    }

    /// `list` names this check for every language (`return-in-loop`) or for its own (`go-return-in-loop`).
    pub fn is_named_in(&self, list: &[String]) -> bool {
        let prefix = lang::for_path(&self.path).map(|known| known.prefix);

        list.iter().any(|id| {
            *id == self.check
                || prefix.is_some_and(|p| lang::strip_prefix(id, p) == Some(&self.check))
        })
    }
}
