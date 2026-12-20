use std::path::{Path, PathBuf};

/// The path with symlinks resolved, or its absolute form when it does not exist; git reports files this way.
// Used by the scan and by git's changed files, so both sides spell a path alike.
// oml-ignore: one-line-function
pub fn real(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| absolute(path))
}

/// The absolute form of a path, or the path itself when the working folder is unknown.
// Used wherever two spellings of one file must meet: the scan, the baseline and the config.
// oml-ignore: one-line-function
pub fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}
