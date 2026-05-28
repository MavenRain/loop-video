//! The crate-wide error type.

use std::{fmt, num::TryFromIntError, path::PathBuf};

/// Every way `loop-video` can fail.
///
/// There is one variant per underlying failure mode.  Each wraps the
/// dependency error where there is one, so `?` propagates cleanly through
/// the crate via the [`From`] impls below.
pub enum Error {
    /// A filesystem or `mp4-merge` I/O failure.
    Io(std::io::Error),
    /// A play count that does not fit in a `usize` on this platform.
    IntConversion(TryFromIntError),
    /// `--times` was zero; a clip must play at least once.
    ZeroTimes,
    /// The input path does not exist.
    InputNotFound(PathBuf),
    /// The input and output paths refer to the same file.
    InputIsOutput(PathBuf),
    /// The output already exists and `--force` was not given.
    OutputExists(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::IntConversion(e) => write!(f, "play count out of range: {e}"),
            Self::ZeroTimes => write!(f, "--times must be at least 1"),
            Self::InputNotFound(p) => write!(f, "input not found: {}", p.display()),
            Self::InputIsOutput(p) => {
                write!(f, "input and output are the same file: {}", p.display())
            }
            Self::OutputExists(p) => write!(
                f,
                "output already exists: {} (pass --force to overwrite)",
                p.display()
            ),
        }
    }
}

// `std::error::Error` requires `Debug`; delegate to `Display` so the
// message stays readable when an error is printed with `{:?}`.
impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        <Self as fmt::Display>::fmt(self, f)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::IntConversion(e) => Some(e),
            Self::ZeroTimes
            | Self::InputNotFound(_)
            | Self::InputIsOutput(_)
            | Self::OutputExists(_) => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<TryFromIntError> for Error {
    fn from(e: TryFromIntError) -> Self {
        Self::IntConversion(e)
    }
}
