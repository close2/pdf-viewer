//! The ZIP container an OPC package lives in, written and read for the parts this crate makes.
//!
//! ECMA-388 section 9 places an XPS document in an Open Packaging Conventions package, which
//! ECMA-376 Part 2 carries in a ZIP archive (PKWARE's `APPNOTE.TXT`, the version ECMA-376 Part 2
//! Annex C names). What is written here is the smallest form that names every part once:
//! a local header and the part's bytes, then the central directory and its end record. Each
//! part is either deflated (method 8) or, for a PNG that is already deflated, stored (method 0).
//!
//! **No ZIP64.** A part or an archive past four gibibytes, or more than 65 535 parts, is refused
//! with [`ZipError::TooLarge`] rather than written in a form a reader would misread; a print job
//! that large has already failed RFC 0017 §3.8's 512 MB `--max-spool` many times over.
//!
//! The reader takes only what the writer makes: methods 0 and 8, no encryption, no data
//! descriptors, and every inflated byte counted against a budget, because a package is bytes
//! from wherever it was handed over (`CLAUDE.md` principle 3's decompression bombs).

use std::io::{Read as _, Write as _};

/// One part of the package as the archive holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    /// The part's name without its leading slash (ECMA-376 Part 2 Annex C's ZIP item name).
    pub(crate) name: String,
    /// The part's bytes, uncompressed.
    pub(crate) data: Vec<u8>,
}

/// Why an archive could not be written or read.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ZipError {
    /// A part, the archive, or the part count is past what a ZIP without ZIP64 states.
    #[error("the package is past what a ZIP archive without ZIP64 can state")]
    TooLarge,
    /// The bytes are not an archive this crate wrote: a record is missing, truncated or of a
    /// kind the writer never makes.
    #[error("the archive is not one this writer makes: {0}")]
    Malformed(&'static str),
    /// A part inflated past the budget the reader was given.
    #[error("a part inflates past the reader's budget of {0} bytes")]
    OverBudget(u64),
    /// A part's bytes do not match the CRC-32 its directory entry states.
    #[error("the part {0} does not match its CRC-32")]
    Checksum(String),
    /// Deflating a part failed.
    #[error("deflating a part failed: {0}")]
    Deflate(String),
    /// A part name that is not UTF-8, which every name the writer writes is.
    #[error("the archive is not one this writer makes: a part name that is not UTF-8: {0}")]
    NameNotText(std::str::Utf8Error),
    /// A part's deflate stream did not inflate: the decoder's words, kept as a sentence because
    /// `io::Error` is neither `Clone` nor `Eq`, exactly as [`Self::Deflate`] keeps them.
    #[error("the archive is not one this writer makes: a deflate stream that does not decode: {0}")]
    Inflate(String),
}

const LOCAL_HEADER: u32 = 0x0403_4b50;
const CENTRAL_HEADER: u32 = 0x0201_4b50;
const END_OF_DIRECTORY: u32 = 0x0605_4b50;
/// APPNOTE's "version needed to extract" for deflate: 2.0.
const VERSION: u16 = 20;
/// 1980-01-01, the earliest date a DOS date field states; a package carries no time of its own.
const DOS_DATE: u16 = 0x0021;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;

/// Writes `entries` as one archive, deflating those not marked stored.
pub(crate) fn write(entries: &[(Entry, bool)]) -> Result<Vec<u8>, ZipError> {
    let mut out = Vec::new();
    let mut directory = Vec::new();
    // Each `try_from` in this function refuses for one reason, a value past its field's width,
    // which is what `TooLarge` names.
    let count = u16::try_from(entries.len()).map_err(|_| ZipError::TooLarge)?;
    for (entry, stored) in entries {
        let offset = u32::try_from(out.len()).map_err(|_| ZipError::TooLarge)?;
        let (method, body) = if *stored {
            (STORED, entry.data.clone())
        } else {
            (DEFLATED, deflate(&entry.data)?)
        };
        let mut crc = flate2::Crc::new();
        crc.update(&entry.data);
        let crc = crc.sum();
        let compressed = u32::try_from(body.len()).map_err(|_| ZipError::TooLarge)?;
        let size = u32::try_from(entry.data.len()).map_err(|_| ZipError::TooLarge)?;
        let name_length = u16::try_from(entry.name.len()).map_err(|_| ZipError::TooLarge)?;
        let common = |record: &mut Vec<u8>| {
            put16(record, method);
            put16(record, 0);
            put16(record, DOS_DATE);
            put32(record, crc);
            put32(record, compressed);
            put32(record, size);
            put16(record, name_length);
            put16(record, 0);
        };
        put32(&mut out, LOCAL_HEADER);
        put16(&mut out, VERSION);
        put16(&mut out, 0);
        common(&mut out);
        out.extend_from_slice(entry.name.as_bytes());
        out.extend_from_slice(&body);

        put32(&mut directory, CENTRAL_HEADER);
        put16(&mut directory, VERSION);
        put16(&mut directory, VERSION);
        put16(&mut directory, 0);
        common(&mut directory);
        put16(&mut directory, 0);
        put16(&mut directory, 0);
        put16(&mut directory, 0);
        put32(&mut directory, 0);
        put32(&mut directory, offset);
        directory.extend_from_slice(entry.name.as_bytes());
    }
    let directory_offset = u32::try_from(out.len()).map_err(|_| ZipError::TooLarge)?;
    let directory_size = u32::try_from(directory.len()).map_err(|_| ZipError::TooLarge)?;
    out.extend_from_slice(&directory);
    put32(&mut out, END_OF_DIRECTORY);
    put16(&mut out, 0);
    put16(&mut out, 0);
    put16(&mut out, count);
    put16(&mut out, count);
    put32(&mut out, directory_size);
    put32(&mut out, directory_offset);
    put16(&mut out, 0);
    u32::try_from(out.len()).map_err(|_| ZipError::TooLarge)?;
    Ok(out)
}

/// Raw deflate (RFC 1951), which is what ZIP's method 8 holds.
fn deflate(data: &[u8]) -> Result<Vec<u8>, ZipError> {
    let mut encoder =
        flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
    encoder
        .write_all(data)
        .map_err(|error| ZipError::Deflate(error.to_string()))?;
    encoder
        .finish()
        .map_err(|error| ZipError::Deflate(error.to_string()))
}

/// Reads every part of an archive, inflating no more than `budget` bytes in all.
pub(crate) fn read(bytes: &[u8], budget: u64) -> Result<Vec<Entry>, ZipError> {
    let end = find_end(bytes)?;
    // A `u32` offset into `bytes` fails to be a `usize` only on a target narrower than 32 bits,
    // where no slice could hold it either; the variant names the field.
    let count = usize::from(get16(bytes, end.saturating_add(10))?);
    let mut at = usize::try_from(get32(bytes, end.saturating_add(16))?)
        .map_err(|_| ZipError::Malformed("directory offset"))?;
    let mut left = budget;
    let mut entries = Vec::with_capacity(count.min(4096));
    for _ in 0..count {
        if get32(bytes, at)? != CENTRAL_HEADER {
            return Err(ZipError::Malformed("central directory record"));
        }
        let flags = get16(bytes, at.saturating_add(8))?;
        let method = get16(bytes, at.saturating_add(10))?;
        let crc = get32(bytes, at.saturating_add(16))?;
        let size = get32(bytes, at.saturating_add(24))?;
        let name_length = usize::from(get16(bytes, at.saturating_add(28))?);
        let extra_length = usize::from(get16(bytes, at.saturating_add(30))?);
        let comment_length = usize::from(get16(bytes, at.saturating_add(32))?);
        // As the directory offset: refused only on a target narrower than 32 bits.
        let local = usize::try_from(get32(bytes, at.saturating_add(42))?)
            .map_err(|_| ZipError::Malformed("local offset"))?;
        let name = slice(bytes, at.saturating_add(46), name_length)?;
        let name = std::str::from_utf8(name)
            .map_err(ZipError::NameNotText)?
            .to_owned();
        if flags != 0 {
            return Err(ZipError::Malformed("encryption or a data descriptor"));
        }
        if u64::from(size) > left {
            return Err(ZipError::OverBudget(budget));
        }
        left = left.saturating_sub(u64::from(size));
        let body = local_body(bytes, local, at)?;
        let data = match method {
            STORED => body.to_vec(),
            DEFLATED => inflate(body, size)?,
            _ => {
                return Err(ZipError::Malformed(
                    "a compression method other than 0 or 8",
                ));
            }
        };
        let mut check = flate2::Crc::new();
        check.update(&data);
        if check.sum() != crc {
            return Err(ZipError::Checksum(name));
        }
        entries.push(Entry { name, data });
        at = at
            .saturating_add(46)
            .saturating_add(name_length)
            .saturating_add(extra_length)
            .saturating_add(comment_length);
    }
    Ok(entries)
}

/// The end-of-central-directory record, searched for from the end across the longest comment a
/// ZIP can carry.
fn find_end(bytes: &[u8]) -> Result<usize, ZipError> {
    const RECORD: usize = 22;
    let last = bytes
        .len()
        .checked_sub(RECORD)
        .ok_or(ZipError::Malformed("shorter than an end record"))?;
    let first = last.saturating_sub(usize::from(u16::MAX));
    (first..=last)
        .rev()
        .find(|&at| get32(bytes, at).is_ok_and(|signature| signature == END_OF_DIRECTORY))
        .ok_or(ZipError::Malformed("no end-of-central-directory record"))
}

/// The compressed bytes after the local header at `at`, as long as its directory record states.
///
/// The local header's flags, method, time, date, CRC-32, sizes and name are the central record's
/// (`central`, the record's offset) byte for byte: APPNOTE section 4.4 states each in both, and a
/// local header that says otherwise is damage the directory alone would not show.
fn local_body(bytes: &[u8], at: usize, central: usize) -> Result<&[u8], ZipError> {
    if get32(bytes, at)? != LOCAL_HEADER {
        return Err(ZipError::Malformed("local header"));
    }
    let name_length = usize::from(get16(bytes, at.saturating_add(26))?);
    let extra_length = usize::from(get16(bytes, at.saturating_add(28))?);
    let central_name_length = usize::from(get16(bytes, central.saturating_add(28))?);
    if slice(bytes, at.saturating_add(6), 20)? != slice(bytes, central.saturating_add(8), 20)?
        || slice(bytes, at.saturating_add(30), name_length)?
            != slice(bytes, central.saturating_add(46), central_name_length)?
    {
        return Err(ZipError::Malformed(
            "a local header that is not its directory record's",
        ));
    }
    let compressed = get32(bytes, central.saturating_add(20))?;
    let start = at
        .saturating_add(30)
        .saturating_add(name_length)
        .saturating_add(extra_length);
    // A `u32` is a `usize` everywhere but a target narrower than 32 bits.
    let length = usize::try_from(compressed).map_err(|_| ZipError::Malformed("compressed size"))?;
    slice(bytes, start, length)
}

/// Inflates `body`, refusing to produce more than the `size` the directory states.
fn inflate(body: &[u8], size: u32) -> Result<Vec<u8>, ZipError> {
    let expected = u64::from(size);
    let mut data = Vec::new();
    flate2::read::DeflateDecoder::new(body)
        .take(expected.saturating_add(1))
        .read_to_end(&mut data)
        .map_err(|error| ZipError::Inflate(error.to_string()))?;
    if u64::try_from(data.len()).ok() != Some(expected) {
        return Err(ZipError::Malformed(
            "a part whose size is not the one stated",
        ));
    }
    Ok(data)
}

fn slice(bytes: &[u8], at: usize, length: usize) -> Result<&[u8], ZipError> {
    at.checked_add(length)
        .and_then(|end| bytes.get(at..end))
        .ok_or(ZipError::Malformed("a record past the end of the archive"))
}

fn get16(bytes: &[u8], at: usize) -> Result<u16, ZipError> {
    let field = slice(bytes, at, 2)?;
    Ok(u16::from_le_bytes([field[0], field[1]]))
}

fn get32(bytes: &[u8], at: usize) -> Result<u32, ZipError> {
    let field = slice(bytes, at, 4)?;
    Ok(u32::from_le_bytes([field[0], field[1], field[2], field[3]]))
}

fn put16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_reads_back_part_for_part() {
        let parts = vec![
            (
                Entry {
                    name: "a/b.xml".into(),
                    data: b"<x/>".repeat(100),
                },
                false,
            ),
            (
                Entry {
                    name: "c.png".into(),
                    data: vec![1, 2, 3],
                },
                true,
            ),
        ];
        let bytes = write(&parts).unwrap_or_default();
        let read = read(&bytes, 1 << 20).unwrap_or_default();
        let expected: Vec<Entry> = parts.into_iter().map(|(entry, _)| entry).collect();
        assert_eq!(read, expected);
    }

    #[test]
    fn a_part_past_the_budget_is_refused() {
        let parts = vec![(
            Entry {
                name: "big".into(),
                data: vec![0; 10_000],
            },
            false,
        )];
        let bytes = write(&parts).unwrap_or_default();
        assert_eq!(read(&bytes, 9_999), Err(ZipError::OverBudget(9_999)));
    }

    /// A name byte that is not UTF-8 is refused with the decoder's position, not as a record of
    /// the wrong kind.
    #[test]
    fn a_part_name_that_is_not_utf8_says_where_it_stops() {
        let parts = vec![(
            Entry {
                name: "ab".into(),
                data: vec![1],
            },
            true,
        )];
        let mut bytes = write(&parts).unwrap_or_default();
        // The directory's copy of the name is the last "ab" in the archive; its second byte
        // becomes a lone continuation byte.
        let at = bytes
            .windows(2)
            .rposition(|pair| pair == b"ab")
            .map_or(0, |at| at.saturating_add(1));
        if let Some(byte) = bytes.get_mut(at) {
            *byte = 0x80;
        }
        match read(&bytes, 1 << 20) {
            Err(ZipError::NameNotText(cause)) => assert_eq!(cause.valid_up_to(), 1),
            other => panic!("expected NameNotText, read {other:?}"),
        }
    }

    /// A deflate stream that does not decode carries the decoder's words.
    #[test]
    fn a_deflate_stream_that_does_not_decode_carries_the_decoders_words() {
        let parts = vec![(
            Entry {
                name: "x".into(),
                data: b"<x/>".repeat(10),
            },
            false,
        )];
        let mut bytes = write(&parts).unwrap_or_default();
        // The first byte of the body, after the 30-byte local header and the one-byte name:
        // `BFINAL` set and `BTYPE` 11, the block type RFC 1951 section 3.2.3 reserves.
        if let Some(byte) = bytes.get_mut(31) {
            *byte = 0xFF;
        }
        match read(&bytes, 1 << 20) {
            Err(ZipError::Inflate(words)) => assert_ne!(words, ""),
            other => panic!("expected Inflate, read {other:?}"),
        }
    }
}
