//! Command-line surface and the validated configuration it produces.
//!
//! [`load`] parses the process arguments with `clap` into a private `Cli`,
//! then converts that into a [`Config`] of domain newtypes.  All values
//! that cross into the engine are newtypes, so an illegal combination is
//! unrepresentable by the time the work begins.

use std::{
    ffi::OsStr,
    fmt,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

use clap::Parser;

use crate::error::Error;

/// Raw, unvalidated arguments as parsed by `clap`.
#[derive(Parser)]
#[command(
    name = "loop-video",
    version,
    about = "Loop an MP4 end-to-end N times into a new file (pure Rust, no ffmpeg)."
)]
struct Cli {
    /// Path to the input `.mp4` file.
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Number of times to play the clip back-to-back (default 2 = twice).
    #[arg(short, long, value_name = "N", default_value_t = 2)]
    times: u32,

    /// Output path (default: `<input-stem>.looped.<ext>` beside the input).
    #[arg(short, long, value_name = "PATH")]
    output: Option<PathBuf>,

    /// Overwrite the output file if it already exists.
    #[arg(short, long)]
    force: bool,
}

/// A path to the clip that will be looped.
pub struct InputPath(PathBuf);

impl From<PathBuf> for InputPath {
    fn from(path: PathBuf) -> Self {
        Self(path)
    }
}

impl AsRef<Path> for InputPath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

/// A destination path for the looped output.
pub struct OutputPath(PathBuf);

impl OutputPath {
    /// Derive the default output path from the input: the input file name
    /// with a `.looped` infix before its extension, in the same directory.
    /// A missing stem falls back to `output` and a missing extension to
    /// `mp4`.
    #[must_use]
    pub fn derived_from(input: &InputPath) -> Self {
        let path = input.as_ref();
        let stem = path.file_stem().and_then(OsStr::to_str).unwrap_or("output");
        let ext = path.extension().and_then(OsStr::to_str).unwrap_or("mp4");
        Self(path.with_file_name(format!("{stem}.looped.{ext}")))
    }
}

impl From<PathBuf> for OutputPath {
    fn from(path: PathBuf) -> Self {
        Self(path)
    }
}

impl AsRef<Path> for OutputPath {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for OutputPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.display())
    }
}

/// The number of times the clip is played, guaranteed positive.
pub struct LoopCount(NonZeroU32);

impl LoopCount {
    /// Build a play count, rejecting zero.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ZeroTimes`] when `times` is `0`.
    pub fn new(times: u32) -> Result<Self, Error> {
        NonZeroU32::new(times).map(Self).ok_or(Error::ZeroTimes)
    }

    /// The number of copies to concatenate, as a `usize`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::IntConversion`] if the count does not fit in a
    /// `usize`, which is only reachable where `usize` is narrower than 32
    /// bits.
    pub fn repeats(&self) -> Result<usize, Error> {
        usize::try_from(self.0.get()).map_err(Error::IntConversion)
    }
}

/// Whether an existing output file may be overwritten.
#[derive(Clone, Copy)]
pub enum Overwrite {
    /// Overwrite the output if it already exists (`--force`).
    Allow,
    /// Refuse to overwrite an existing output file.
    Forbid,
}

/// The fully validated configuration for one looping run.
pub struct Config {
    input: InputPath,
    output: OutputPath,
    times: LoopCount,
    overwrite: Overwrite,
}

impl Config {
    /// Consume the configuration into the parts the engine needs.
    #[must_use]
    pub fn into_parts(self) -> (InputPath, OutputPath, LoopCount, Overwrite) {
        (self.input, self.output, self.times, self.overwrite)
    }
}

impl TryFrom<Cli> for Config {
    type Error = Error;

    fn try_from(cli: Cli) -> Result<Self, Error> {
        let times = LoopCount::new(cli.times)?;
        let input = InputPath::from(cli.input);
        let output = cli
            .output
            .map_or_else(|| OutputPath::derived_from(&input), OutputPath::from);
        let overwrite = if cli.force {
            Overwrite::Allow
        } else {
            Overwrite::Forbid
        };
        Ok(Self {
            input,
            output,
            times,
            overwrite,
        })
    }
}

/// Parse the process arguments into a validated [`Config`].
///
/// # Errors
///
/// Returns an [`Error`] when the arguments are present but invalid, such
/// as `--times 0`.  `clap` handles `--help`/`--version` and malformed
/// usage by printing and exiting the process directly.
pub fn load() -> Result<Config, Error> {
    Config::try_from(Cli::parse())
}

#[cfg(test)]
mod tests {
    use super::{Cli, Config, InputPath, LoopCount, OutputPath};
    use std::path::{Path, PathBuf};

    fn check(holds: bool, msg: &str) -> Result<(), String> {
        holds.then_some(()).ok_or_else(|| msg.to_string())
    }

    #[test]
    fn output_is_derived_beside_input_with_looped_infix() -> Result<(), String> {
        let input = InputPath::from(PathBuf::from("videos/clip.mp4"));
        let output = OutputPath::derived_from(&input);
        check(
            output.as_ref() == Path::new("videos/clip.looped.mp4"),
            &format!("unexpected derived output: {output}"),
        )
    }

    #[test]
    fn output_defaults_extension_when_input_has_none() -> Result<(), String> {
        let input = InputPath::from(PathBuf::from("clip"));
        let output = OutputPath::derived_from(&input);
        check(
            output.as_ref() == Path::new("clip.looped.mp4"),
            &format!("unexpected derived output: {output}"),
        )
    }

    #[test]
    fn zero_times_is_rejected() -> Result<(), String> {
        let err = LoopCount::new(0)
            .err()
            .ok_or_else(|| "expected zero to be rejected".to_string())?;
        check(
            err.to_string().contains("at least 1"),
            &format!("unexpected error message: {err}"),
        )
    }

    #[test]
    fn repeats_matches_requested_count() -> Result<(), String> {
        let count = LoopCount::new(3)
            .map_err(|e| e.to_string())?
            .repeats()
            .map_err(|e| e.to_string())?;
        check(count == 3, &format!("expected 3 repeats, got {count}"))
    }

    #[test]
    fn explicit_output_overrides_default() -> Result<(), String> {
        let cli = Cli {
            input: PathBuf::from("clip.mp4"),
            times: 2,
            output: Some(PathBuf::from("custom.mp4")),
            force: false,
        };
        let config = Config::try_from(cli).map_err(|e| e.to_string())?;
        let (_, output, _, _) = config.into_parts();
        check(
            output.as_ref() == Path::new("custom.mp4"),
            &format!("expected custom.mp4, got {output}"),
        )
    }
}
