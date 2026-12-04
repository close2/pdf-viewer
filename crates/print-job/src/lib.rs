//! A print job as Windows' print system takes it: the print display list written as a native XPS
//! package, read back, and checked against the oracle (RFC 0017, phase 2).
//!
//! **One responsibility: the display list into XPS and back.** The list is the one
//! `Query::PrintPage` answers under the print intent (ADR 4339 point 1), so every decision the
//! screen makes for paper — Table 167's flags, the fields' current values, optional content — is
//! already made when this crate sees it, and it reads no document. What it writes is RFC 0017
//! §3.5's exact rows as ECMA-388 markup, with every other construct the oracle's raster of that
//! region, named ([`xps::Fallback`], ADR 4427). What it reads is what it wrote ([`xps::read()`]), so
//! that [`check::read_back`] can hold the package to the oracle on any machine (ADR 4428).
//!
//! ```text
//!   print display list ──► xps::write ──► package bytes ──► (print-windows, later)
//!          │                                   │
//!          │                               xps::read
//!          ▼                                   ▼
//!   render-cpu (oracle) ◄── check::read_back ──► render-cpu (read-back)
//! ```
//!
//! No byte of the document is in the package: images are PNG of decoded samples (`image`'s one
//! writer), colours the oracle's sRGB ([`xps`]'s one colour writer), so that `Q1835`'s answer,
//! whichever it is, attaches to one function each (ADR 4426), and text is glyph runs over fonts this
//! crate rebuilds from the outlines the oracle fills, never the document's font programs (ADR
//! 4422).
#![forbid(unsafe_code)]

pub mod check;
mod image;
pub mod ticket;
pub mod xps;
