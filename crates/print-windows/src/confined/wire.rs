//! The confined worker's messages on its two pipes (ADR 5080): each a frame of a JSON header and a
//! byte payload, and the codec of every value the print system's calls carry.
//!
//! ```text
//!   frame := header-length (u32, little-endian) · header (UTF-8 JSON object)
//!            · payload-length (u64, little-endian) · payload
//! ```
//!
//! The header carries the names, numbers and sentences; the payload the one large thing a message
//! has — the document, a package, a band stream, a PNG sample — so none of it is ever escaped into
//! JSON. **Both sides read what the other wrote as untrusted**: the broker reads a worker that has
//! read a hostile document, so every length is held to a limit before anything is allocated for it,
//! and a value of the wrong shape is a [`WireError`], never a default.

use std::io::{Read, Write};

use print_job::capabilities::{BinFeature, InputBin};
use serde_json::{Value, json};

use crate::devmode::Devmode;
use crate::wait::Ended;
use crate::{Error, PackageTarget, QueueDefaults, SheetPaper, Spooled, Transport};

/// The largest header either side reads: a report's lines and a queue's bins are well inside it.
const HEADER_LIMIT: u32 = 16 << 20;

/// A message that does not read.
#[derive(Debug, thiserror::Error)]
pub enum WireError {
    /// The pipe failed or ended inside a frame.
    #[error("the pipe failed: {0}")]
    Pipe(#[from] std::io::Error),
    /// A length past what the reader takes.
    #[error("a {what} of {length} bytes is past the {limit} this side reads")]
    TooLong {
        /// The header or the payload.
        what: &'static str,
        /// The length the frame stated.
        length: u64,
        /// The reader's limit.
        limit: u64,
    },
    /// The header is not a JSON object, or a value in it is not of the shape stated.
    #[error("the message does not read: {0}")]
    Shape(String),
}

/// One message: its header and its payload, which is empty where the message has none.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// The JSON object.
    pub header: Value,
    /// The bytes.
    pub payload: Vec<u8>,
}

/// Writes one frame and flushes it.
///
/// # Errors
///
/// The pipe's.
pub fn write(output: &mut impl Write, header: &Value, payload: &[u8]) -> std::io::Result<()> {
    let text = header.to_string();
    let length = u32::try_from(text.len())
        .map_err(|_| std::io::Error::other("a header past 4 GiB is not written"))?;
    output.write_all(&length.to_le_bytes())?;
    output.write_all(text.as_bytes())?;
    output.write_all(&(payload.len() as u64).to_le_bytes())?;
    output.write_all(payload)?;
    output.flush()
}

/// Reads one frame whose payload is at most `payload_limit` bytes; `None` where the pipe ended
/// cleanly before a frame began.
///
/// # Errors
///
/// [`WireError`] for a pipe that failed or ended inside the frame, a length past its limit, or a
/// header that is not a JSON object.
pub fn read(input: &mut impl Read, payload_limit: u64) -> Result<Option<Frame>, WireError> {
    let mut length = [0_u8; 4];
    let mut got = 0;
    while got < length.len() {
        match input.read(&mut length[got..])? {
            0 if got == 0 => return Ok(None),
            0 => return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof).into()),
            read => got = got.saturating_add(read),
        }
    }
    let length = u32::from_le_bytes(length);
    if length > HEADER_LIMIT {
        return Err(WireError::TooLong {
            what: "header",
            length: u64::from(length),
            limit: u64::from(HEADER_LIMIT),
        });
    }
    let header = exactly(input, u64::from(length))?;
    let header: Value =
        serde_json::from_slice(&header).map_err(|error| WireError::Shape(error.to_string()))?;
    if !header.is_object() {
        return Err(WireError::Shape("the header is not an object".to_owned()));
    }
    let mut length = [0_u8; 8];
    input.read_exact(&mut length)?;
    let length = u64::from_le_bytes(length);
    if length > payload_limit {
        return Err(WireError::TooLong {
            what: "payload",
            length,
            limit: payload_limit,
        });
    }
    let payload = exactly(input, length)?;
    Ok(Some(Frame { header, payload }))
}

/// `length` bytes, read into a buffer that grows with what arrives rather than one allocated for
/// what the frame claims.
fn exactly(input: &mut impl Read, length: u64) -> Result<Vec<u8>, WireError> {
    let mut bytes = Vec::new();
    let read = input.take(length).read_to_end(&mut bytes)?;
    if read as u64 != length {
        return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof).into());
    }
    Ok(bytes)
}

/// A shape error naming what was expected.
pub(crate) fn shape(what: &str) -> WireError {
    WireError::Shape(format!("{what} is missing or not of its shape"))
}

/// `header[key]` as a string.
pub(crate) fn text<'a>(header: &'a Value, key: &str) -> Result<&'a str, WireError> {
    header[key].as_str().ok_or_else(|| shape(key))
}

/// `header[key]` as a string or null.
pub(crate) fn text_or_null(header: &Value, key: &str) -> Result<Option<String>, WireError> {
    match &header[key] {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(text.clone())),
        _ => Err(shape(key)),
    }
}

/// `value` as a list of strings.
pub(crate) fn texts(value: &Value, what: &str) -> Result<Vec<String>, WireError> {
    value
        .as_array()
        .ok_or_else(|| shape(what))?
        .iter()
        .map(|item| item.as_str().map(str::to_owned).ok_or_else(|| shape(what)))
        .collect()
}

/// `value` as a whole number in `T`'s range.
pub(crate) fn number<T: TryFrom<i64>>(value: &Value, what: &str) -> Result<T, WireError> {
    value
        .as_i64()
        .and_then(|number| T::try_from(number).ok())
        .ok_or_else(|| shape(what))
}

/// A failure as the worker is told it: the variants a job's report words differently by name, the
/// rest as the sentence the broker's error said.
pub(crate) fn error_to(error: &Error) -> Value {
    match error {
        Error::NotWindows => json!({ "kind": "not_windows" }),
        Error::PrinterNotFound(name) => json!({ "kind": "printer_not_found", "name": name }),
        Error::NoDefaultPrinter => json!({ "kind": "no_default_printer" }),
        other => json!({ "kind": "said", "text": other.to_string() }),
    }
}

/// [`error_to`]'s reading.
pub(crate) fn error_from(value: &Value) -> Result<Error, WireError> {
    match text(value, "kind")? {
        "not_windows" => Ok(Error::NotWindows),
        "printer_not_found" => Ok(Error::PrinterNotFound(text(value, "name")?.to_owned())),
        "no_default_printer" => Ok(Error::NoDefaultPrinter),
        "said" => Ok(Error::Brokered(text(value, "text")?.to_owned())),
        _ => Err(shape("an error's kind")),
    }
}

/// A queue's defaults.
pub(crate) fn queue_to(queue: &QueueDefaults) -> Value {
    let devmode = queue.devmode;
    json!({
        "devmode": [devmode.fields, devmode.paper, devmode.copies, devmode.print_quality,
                    devmode.y_resolution, devmode.duplex, devmode.collate],
        "resolutions": queue.resolutions.iter().map(|&(x, y)| json!([x, y])).collect::<Vec<_>>(),
        "xps_driver": queue.xps_driver,
    })
}

/// [`queue_to`]'s reading.
pub(crate) fn queue_from(value: &Value) -> Result<QueueDefaults, WireError> {
    let fields = value["devmode"]
        .as_array()
        .filter(|fields| fields.len() == 7)
        .ok_or_else(|| shape("the DEVMODE's seven members"))?;
    let member = |at: usize| number::<i16>(&fields[at], "a DEVMODE member");
    let devmode = Devmode {
        fields: number(&fields[0], "dmFields")?,
        paper: member(1)?,
        copies: member(2)?,
        print_quality: member(3)?,
        y_resolution: member(4)?,
        duplex: member(5)?,
        collate: member(6)?,
    };
    let resolutions = value["resolutions"]
        .as_array()
        .ok_or_else(|| shape("the resolutions"))?
        .iter()
        .map(|pair| match pair.as_array().map(Vec::as_slice) {
            Some([x, y]) => Ok((number(x, "a resolution")?, number(y, "a resolution")?)),
            _ => Err(shape("a resolution")),
        })
        .collect::<Result<_, _>>()?;
    let xps_driver = match &value["xps_driver"] {
        Value::Null => None,
        Value::Bool(xps) => Some(*xps),
        _ => return Err(shape("xps_driver")),
    };
    Ok(QueueDefaults {
        devmode,
        resolutions,
        xps_driver,
    })
}

/// A queue's input bins.
pub(crate) fn bins_to(bins: &[InputBin]) -> Value {
    bins.iter()
        .map(|bin| {
            json!({
                "feature": match bin.feature {
                    BinFeature::Job => "job",
                    BinFeature::Document => "document",
                    BinFeature::Page => "page",
                },
                "namespace": bin.namespace,
                "name": bin.name,
                "written": bin.written,
                "display_name": bin.display_name,
            })
        })
        .collect()
}

/// [`bins_to`]'s reading.
pub(crate) fn bins_from(value: &Value) -> Result<Vec<InputBin>, WireError> {
    value
        .as_array()
        .ok_or_else(|| shape("the bins"))?
        .iter()
        .map(|bin| {
            Ok(InputBin {
                feature: match text(bin, "feature")? {
                    "job" => BinFeature::Job,
                    "document" => BinFeature::Document,
                    "page" => BinFeature::Page,
                    _ => return Err(shape("a bin's feature")),
                },
                namespace: text(bin, "namespace")?.to_owned(),
                name: text(bin, "name")?.to_owned(),
                written: text(bin, "written")?.to_owned(),
                display_name: text_or_null(bin, "display_name")?,
            })
        })
        .collect()
}

/// A sheet's paper, for a band job.
pub(crate) fn paper_to(paper: Option<SheetPaper>) -> Value {
    match paper {
        None => Value::Null,
        Some(SheetPaper::Number(number)) => json!({ "number": number }),
        Some(SheetPaper::Tenths { width, length }) => json!({ "tenths": [width, length] }),
    }
}

/// [`paper_to`]'s reading.
pub(crate) fn paper_from(value: &Value) -> Result<Option<SheetPaper>, WireError> {
    if value.is_null() {
        return Ok(None);
    }
    if let Some(number) = value.get("number") {
        return Ok(Some(SheetPaper::Number(super::wire::number(
            number,
            "a paper's number",
        )?)));
    }
    match value
        .get("tenths")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
    {
        Some([width, length]) => Ok(Some(SheetPaper::Tenths {
            width: number(width, "a paper's width")?,
            length: number(length, "a paper's length")?,
        })),
        _ => Err(shape("a sheet's paper")),
    }
}

/// What a spool answered.
pub(crate) fn spooled_to(spooled: &Spooled) -> Value {
    json!({
        "pages": spooled.pages,
        "target": match spooled.target {
            Transport::Package(PackageTarget::OpenXps) => json!("openxps"),
            Transport::Package(PackageTarget::MsXps) => json!("msxps"),
            Transport::GdiBands { png } => json!({ "gdi_bands": png }),
        },
        "job": spooled.job,
        "waited": match &spooled.waited {
            None => Value::Null,
            Some(Ended::Printed(how)) => json!({ "printed": how }),
            Some(Ended::Failed(how)) => json!({ "failed": how }),
            Some(Ended::StillQueued(how)) => json!({ "still_queued": how }),
        },
    })
}

/// [`spooled_to`]'s reading.
pub(crate) fn spooled_from(value: &Value) -> Result<Spooled, WireError> {
    let target = match &value["target"] {
        Value::String(word) if word == "openxps" => Transport::Package(PackageTarget::OpenXps),
        Value::String(word) if word == "msxps" => Transport::Package(PackageTarget::MsXps),
        other => match other.get("gdi_bands").and_then(Value::as_bool) {
            Some(png) => Transport::GdiBands { png },
            None => return Err(shape("the spool's target")),
        },
    };
    let job = match &value["job"] {
        Value::Null => None,
        job => Some(number(job, "the job's number")?),
    };
    let waited = match &value["waited"] {
        Value::Null => None,
        waited => {
            let said = |key: &str| waited.get(key).and_then(Value::as_str).map(str::to_owned);
            if let Some(how) = said("printed") {
                Some(Ended::Printed(how))
            } else if let Some(how) = said("failed") {
                Some(Ended::Failed(how))
            } else if let Some(how) = said("still_queued") {
                Some(Ended::StillQueued(how))
            } else {
                return Err(shape("how the job ended"));
            }
        }
    };
    Ok(Spooled {
        pages: number(&value["pages"], "the pages spooled")?,
        target,
        job,
        waited,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_reads_back_as_written_and_a_clean_end_is_none() {
        let mut pipe = Vec::new();
        write(&mut pipe, &json!({ "call": "printers" }), b"").unwrap();
        write(
            &mut pipe,
            &json!({ "call": "takes_png", "printer": "P" }),
            b"\x89PNG",
        )
        .unwrap();
        let mut input = pipe.as_slice();
        let first = read(&mut input, 16).unwrap().unwrap();
        assert_eq!(first.header, json!({ "call": "printers" }));
        assert_eq!(first.payload, Vec::<u8>::new());
        let second = read(&mut input, 16).unwrap().unwrap();
        assert_eq!(second.payload, b"\x89PNG");
        assert!(read(&mut input, 16).unwrap().is_none());
    }

    #[test]
    fn a_payload_past_the_limit_is_refused_before_it_is_read() {
        let mut pipe = Vec::new();
        write(&mut pipe, &json!({}), &[0; 32]).unwrap();
        let refused = read(&mut pipe.as_slice(), 31).unwrap_err();
        assert!(matches!(
            refused,
            WireError::TooLong {
                what: "payload",
                length: 32,
                limit: 31
            }
        ));
    }

    #[test]
    fn a_frame_cut_short_or_a_header_not_an_object_is_an_error() {
        let mut pipe = Vec::new();
        write(&mut pipe, &json!({ "a": 1 }), b"abc").unwrap();
        pipe.truncate(pipe.len().saturating_sub(1));
        assert!(matches!(
            read(&mut pipe.as_slice(), 16),
            Err(WireError::Pipe(_))
        ));
        let mut list = Vec::new();
        write(&mut list, &json!([1]), b"").unwrap();
        assert!(matches!(
            read(&mut list.as_slice(), 16),
            Err(WireError::Shape(_))
        ));
    }

    #[test]
    fn every_value_a_call_carries_reads_back_as_written() {
        let queue = QueueDefaults {
            devmode: Devmode {
                fields: 0x0001_0203,
                paper: 9,
                copies: 2,
                print_quality: -4,
                y_resolution: 600,
                duplex: 2,
                collate: 1,
            },
            resolutions: vec![(300, 300), (600, 600)],
            xps_driver: Some(false),
        };
        assert_eq!(queue_from(&queue_to(&queue)).unwrap(), queue);
        let bins = vec![InputBin {
            feature: BinFeature::Page,
            namespace: "urn:driver".to_owned(),
            name: "Tray2".to_owned(),
            written: "ns0000:Tray2".to_owned(),
            display_name: Some("Tray 2".to_owned()),
        }];
        assert_eq!(bins_from(&bins_to(&bins)).unwrap(), bins);
        for paper in [
            None,
            Some(SheetPaper::Number(9)),
            Some(SheetPaper::Tenths {
                width: 2100,
                length: 2970,
            }),
        ] {
            assert_eq!(paper_from(&paper_to(paper)).unwrap(), paper);
        }
        let spooled = Spooled {
            pages: 3,
            target: Transport::GdiBands { png: true },
            job: Some(17),
            waited: Some(Ended::StillQueued("paused".to_owned())),
        };
        assert_eq!(spooled_from(&spooled_to(&spooled)).unwrap(), spooled);
        for error in [
            Error::NotWindows,
            Error::PrinterNotFound("Q".to_owned()),
            Error::NoDefaultPrinter,
        ] {
            assert_eq!(error_from(&error_to(&error)).unwrap(), error);
        }
        let call = Error::Call {
            call: "OpenPrinterW",
            code: 5,
            message: "Access is denied.".to_owned(),
        };
        assert_eq!(
            error_from(&error_to(&call)).unwrap().to_string(),
            call.to_string()
        );
    }
}
