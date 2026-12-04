//! ECMA-388's XPS: the package [`write()`] makes from print display lists, and [`read()`] takes back.

pub mod classify;
mod markup;
mod names;
pub mod read;
pub mod write;
mod zip;

pub use classify::Construct;
pub use markup::SyntaxError;
pub use read::{Limits, ReadError, read};
pub use write::{Fallback, PageToWrite, WriteError, Written, write};
pub use zip::ZipError;
