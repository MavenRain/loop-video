//! `loop-video`: concatenate an MP4 with itself N times into a new file.

mod config;
mod engine;
mod error;

use std::process::ExitCode;

use crate::{config::OutputPath, error::Error};

fn main() -> ExitCode {
    looped().map_or_else(|e| report_error(&e), |o| report_success(&o))
}

/// Parse arguments, build the effect, and run it once at the boundary.
fn looped() -> Result<OutputPath, Error> {
    let config = config::load()?;
    engine::run(config).run()
}

fn report_error(error: &Error) -> ExitCode {
    eprintln!("loop-video: {error}");
    ExitCode::FAILURE
}

fn report_success(output: &OutputPath) -> ExitCode {
    println!("wrote {output}");
    ExitCode::SUCCESS
}
