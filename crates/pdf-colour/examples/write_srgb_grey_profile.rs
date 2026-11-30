//! Writes `data/icc/quorra-srgb-grey.icc`, the profile of this renderer's own `DeviceGray`
//! (ADR 4066), to the path given as the only argument.
//!
//! The profile is checked in rather than generated at build time, and
//! `the_checked_in_profile_is_what_the_generator_writes_every_time` fails until this has been run
//! after a change to the generator:
//!
//! ```text
//! cargo run -p pdf-colour --example write_srgb_grey_profile -- data/icc/quorra-srgb-grey.icc
//! ```

use std::process::ExitCode;

fn main() -> ExitCode {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: write_srgb_grey_profile <path>");
        return ExitCode::from(2);
    };
    match std::fs::write(&path, pdf_colour::colour::srgb_grey_profile()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", path.to_string_lossy());
            ExitCode::FAILURE
        }
    }
}
