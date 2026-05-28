//! The looping engine.
//!
//! It builds the repeated-input list and concatenates it with `mp4-merge`,
//! wrapped as a deferred `comp-cat-rs` [`Io`] so no work happens until the
//! caller runs it at the program boundary.

use comp_cat_rs::effect::io::Io;
use mp4_merge::join_files;

use crate::{
    config::{Config, OutputPath, Overwrite},
    error::Error,
};

/// Build the deferred effect that writes the looped output file.
///
/// The returned [`Io`] performs no work until `run` is called on it.  On
/// success it yields the [`OutputPath`] that was written.
#[must_use]
pub fn run(config: Config) -> Io<Error, OutputPath> {
    Io::suspend(move || execute(config))
}

fn execute(config: Config) -> Result<OutputPath, Error> {
    let (input, output, times, overwrite) = config.into_parts();

    ensure(input.as_ref().try_exists()?, || {
        Error::InputNotFound(input.as_ref().to_path_buf())
    })?;
    ensure(input.as_ref() != output.as_ref(), || {
        Error::InputIsOutput(output.as_ref().to_path_buf())
    })?;
    match overwrite {
        Overwrite::Allow => Ok(()),
        Overwrite::Forbid => ensure(!output.as_ref().try_exists()?, || {
            Error::OutputExists(output.as_ref().to_path_buf())
        }),
    }?;

    let count = times.repeats()?;
    let source = input.as_ref().to_path_buf();
    let inputs = vec![source; count];
    let destination = output.as_ref().to_path_buf();
    join_files(&inputs, &destination, |_progress| {})?;

    Ok(output)
}

/// Succeed when `holds`, otherwise fail with the lazily-built error.
fn ensure(holds: bool, otherwise: impl FnOnce() -> Error) -> Result<(), Error> {
    holds.then_some(()).ok_or_else(otherwise)
}
