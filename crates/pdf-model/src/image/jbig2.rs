//! `JBIG2Decode` (ISO 32000-2 §7.4.7), decoded by the sandboxed worker and delivered as packed
//! bits, which [`super::unpack`] then reads as any one-bit image.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use pdf_sandbox::{Decoded, Request};
use pdf_syntax::{Dictionary, Document, ImageStream, Object, ObjectId};

use super::ImageError;
use super::space::{ColourSpace, Decode, Dictionaries, colour_space};
use super::unpack::{Painting, Raster, Samples, unpack_into};

/// Decodes a JBIG2 image through the sandbox.
///
/// ISO 32000-2 §7.4.7. The stream carries the segments for one page; `/JBIG2Globals` in the
/// filter's own `/DecodeParms` (Table 12) carries the page-0 segments, which several images
/// may share — a scanned book's symbol dictionary is written once and referenced by every
/// page, which is most of why JBIG2 compresses text so well.
///
/// What comes back is packed one bit per pixel in `DeviceGray`'s sense, so it feeds
/// [`unpack_into`] exactly as any other 1-bit image does.
///
/// **A stream that ends inside a segment is drawn from the segments it does carry**, and the second
/// half of the answer is the sentence the worker composed about it — see
/// `pdf_sandbox::decode::shortfall_past_the_last_segment`. Unlike §7.4.6's damaged fax (ADR 0794)
/// there is nothing to leave unpainted: 14492's page information segment states a default pixel
/// value for every pixel of the page before any region is drawn onto it, so the grid is whole and
/// what is short is the regions that reached it. ADR 0823.
pub(super) fn decode_jbig2(
    at: Dictionaries,
    source: &ImageStream,
    (width, height): (u32, u32),
    painting: Painting,
) -> Result<(Raster, Option<String>), ImageError> {
    let Dictionaries {
        document,
        dict,
        resources,
    } = at;
    let bilevel = jbig2_bilevel(document, source, (width, height), 1)?;
    let space = if painting.is_mask {
        ColourSpace::Mask
    } else {
        colour_space(document, dict, resources, painting.into)?
    };
    let decode = Decode::read(document, dict, &space, 1);
    let raster = unpack_into(
        &bilevel.rows,
        (width, height),
        &Samples {
            bits: 1,
            space: &space,
            decode: &decode,
            // Table 87: "a CCITTFaxDecode or JBIG2Decode filter shall always deliver 1-bit
            // samples", and those are the bits below, so §8.9.6.4's test is exact here.
            colour_key: painting.colour_key,
            fill: painting.fill,
            into: painting.into,
            matte: painting.matte,
        },
        painting.one_byte,
    )?;
    Ok((raster, bilevel.stopped_by))
}

/// The one-bit rows a `JBIG2Decode` filter delivers (§7.4.7), read through the sandbox with the
/// filter's own `/JBIG2Globals`, and held to the dictionary's grid — or, at a `reduction` above 1,
/// the mean of each square of that side (`pdf_sandbox::Bilevel::reduction`, ADR 6669).
pub(super) fn jbig2_bilevel(
    document: &Document,
    source: &ImageStream,
    (width, height): (u32, u32),
    reduction: u32,
) -> Result<pdf_sandbox::Bilevel, ImageError> {
    let globals = match source.parms.as_ref() {
        Some(parms) => globals(document, parms)?,
        None => None,
    };

    let decoded = pdf_sandbox::decode(&Request::Jbig2 {
        data: &source.data,
        // not a repair: ISO 32000-2 §7.3.9 treats a null or absent /JBIG2Globals (Table 12) as no
        // entry; any other type is refused above.
        globals: globals.as_deref().unwrap_or_default(),
        reduction,
    })
    .map_err(ImageError::from)?;
    let Decoded::Bilevel(bilevel) = decoded else {
        return Err(ImageError::Malformed {
            detail: "JBIG2 did not decode to bilevel samples".to_owned(),
        });
    };

    // The page information segment and the image dictionary both state the size. They must
    // agree, because the display list carries the dictionary's and the samples carry the
    // segment's.
    if (bilevel.width, bilevel.height) != (width, height) {
        return Err(ImageError::Malformed {
            detail: format!(
                "JBIG2 page is {}x{} but the dictionary says {width}x{height}",
                bilevel.width, bilevel.height
            ),
        });
    }
    Ok(bilevel)
}

/// How many decoded `/JBIG2Globals` bytes one document keeps for its images to share.
///
/// A choice of this program's, not a figure of the standard's: sixteen times what the document's
/// own decoded memo holds (`pdf_syntax::DECODED_BUDGET`, 4 MiB), because a scanned book's symbol
/// dictionary is the one stream every page names and is commonly past that memo's reach. A
/// globals stream that does not fit is decoded for each image that names it, as every stream
/// past a memo is; the answer is the same either way, and only its cost differs. ADR 6173.
const GLOBALS_HELD: usize = 64 << 20;

/// The decoded `/JBIG2Globals` streams of one document, by the object that holds each.
///
/// Review 2498 R06's Y07: the bound on a globals decode was the image's, and the unit an
/// attacker repeats is the image, so one stream named by every image was inflated once per
/// image. A decode of an object's bytes is a function of the bytes, so it is kept in
/// [`Document::derived`] (ADR 2448) and charged against [`GLOBALS_HELD`] once, however many
/// images name it. What is kept is the filter chain's output (§7.4); the JBIG2 segments in it
/// are still decoded only in the confined worker. ADR 6173.
#[derive(Default)]
struct GlobalsHeld(Mutex<Held>);

/// [`GlobalsHeld`]'s contents, behind its lock.
#[derive(Default)]
struct Held {
    /// Each globals stream's decoded bytes, with the clock reading of its last use.
    by_object: HashMap<ObjectId, (Arc<[u8]>, u64)>,
    /// How many decoded bytes `by_object` holds.
    bytes: usize,
    /// A counter that only goes up, which "least recently used" is ordered by.
    clock: u64,
}

impl Held {
    /// The decode held for `object`, marked as used now.
    fn get(&mut self, object: ObjectId) -> Option<Arc<[u8]>> {
        self.clock = self.clock.saturating_add(1);
        let now = self.clock;
        self.by_object.get_mut(&object).map(|(data, used)| {
            *used = now;
            Arc::clone(data)
        })
    }

    /// Keeps `data` for `object`, dropping the least recently used decodes until it fits; a
    /// decode past the whole of [`GLOBALS_HELD`] is not kept.
    fn keep(&mut self, object: ObjectId, data: &Arc<[u8]>) {
        if data.len() > GLOBALS_HELD {
            return;
        }
        while self.bytes.saturating_add(data.len()) > GLOBALS_HELD {
            // A scan rather than a second index ordered by use, as the document's own memo
            // argues: the entries are few, and each cost a decode to fill.
            let Some(oldest) = self
                .by_object
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(object, _)| *object)
            else {
                return;
            };
            if let Some((dropped, _)) = self.by_object.remove(&oldest) {
                self.bytes = self.bytes.saturating_sub(dropped.len());
            }
        }
        self.clock = self.clock.saturating_add(1);
        self.bytes = self.bytes.saturating_add(data.len());
        self.by_object
            .insert(object, (Arc::clone(data), self.clock));
    }
}

/// The decoded `/JBIG2Globals` of one image's `/DecodeParms` (Table 12), or `None` for none.
///
/// A globals stream that will not decode is reported rather than skipped: without its symbol
/// dictionary the page would decode to blank or to nothing, and "the image is empty" is a far
/// worse answer than "the image needs a stream I could not read". An entry of another type than
/// Table 12's `stream` is the same loss, and is reported the same way (ADR 3284); a null or an
/// undefined object's reference is §7.3.9's absent entry, and the image is decoded with no global
/// segments, as for no entry at all.
///
/// A stream reached through a reference is decoded once per document while [`GlobalsHeld`] keeps
/// it, and every image naming it is handed the same bytes (ADR 6173).
fn globals(document: &Document, parms: &Dictionary) -> Result<Option<Arc<[u8]>>, ImageError> {
    let object = match parms.get("JBIG2Globals") {
        Some(Object::Reference(object)) => Some(*object),
        _ => None,
    };
    let memo = document.derived::<GlobalsHeld>();
    if let Some(object) = object
        && let Some(held) = memo
            .0
            .lock()
            // not a repair: a lock poisoned by a panic elsewhere; every entry it holds is a whole
            // decode of its object, and at worst its byte count is off, which costs and never answers.
            .unwrap_or_else(PoisonError::into_inner)
            .get(object)
    {
        return Ok(Some(held));
    }
    match document.get_key(parms, "JBIG2Globals") {
        Object::Stream(stream) => {
            let data =
                document
                    .decoded_stream_data(&stream)
                    .ok_or_else(|| ImageError::Malformed {
                        detail: "/JBIG2Globals did not decode".to_owned(),
                    })?;
            if let Some(object) = object {
                memo.0
                    .lock()
                    // not a repair: as above.
                    .unwrap_or_else(PoisonError::into_inner)
                    .keep(object, &data);
            }
            Ok(Some(data))
        }
        Object::Null => Ok(None),
        other => Err(ImageError::Malformed {
            detail: format!(
                "/JBIG2Globals is {}, where Table 12 states a stream",
                other.type_name()
            ),
        }),
    }
}

#[cfg(test)]
mod tests {

    use pdf_syntax::{Dictionary, Document, ImageStream, Name, Object, ObjectId};

    use super::{Arc, ImageError, jbig2_bilevel};

    /// 2142-D03. Table 12 gives `/JBIG2Globals` the type `stream`, and an entry of another type
    /// carries none of the global segments the image's own segments refer to; it is reported by
    /// name, as a globals stream that will not decode is, rather than skipped (ADR 3284).
    #[test]
    fn a_globals_entry_that_is_not_a_stream_is_reported() {
        let body = b"%PDF-1.7\n\
                     1 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n\
                     2 0 obj\n<< /Type /Catalog /Pages 1 0 R >>\nendobj\n\
                     3 0 obj\n<< /Segments 0 >>\nendobj\n\
                     trailer\n<< /Root 2 0 R >>\n";
        let document = Document::open(body.to_vec()).expect("the file is openable");
        let mut parms = Dictionary::new();
        parms.insert(
            Name::new(b"JBIG2Globals".to_vec()),
            Object::Reference(ObjectId::new(3, 0)),
        );
        let source = ImageStream {
            codec: Some(b"JBIG2Decode".to_vec()),
            parms: Some(parms),
            data: Arc::from(&[][..]),
        };
        let answer = jbig2_bilevel(&document, &source, (1, 1), 1);
        assert!(
            matches!(
                &answer,
                Err(ImageError::Malformed { detail }) if detail.contains("Table 12 states a stream")
            ),
            "a dictionary under /JBIG2Globals was not reported: {answer:?}"
        );
    }
    /// Review 2498 R06, 2493-Y07. A `/JBIG2Globals` stream is the page-0 segments every image of
    /// a scanned book names, so its decode is a property of the document rather than of one image:
    /// one stream that inflates past what the document's decoded memo keeps, named by two images,
    /// is inflated once and the second image is handed the same bytes (ADR 6173).
    #[test]
    fn one_globals_stream_named_by_two_images_is_decoded_once() {
        // §7.4.5's run-length code: a length byte of 129 repeats the next byte 257 − 129 = 128
        // times, so 2^16 such pairs are 8 MiB of zeros, twice what `DECODED_BUDGET` holds.
        let mut encoded = [129u8, 0].repeat(1 << 16);
        encoded.push(128);
        let mut body = format!(
            "%PDF-1.7\n\
             1 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n\
             2 0 obj\n<< /Type /Catalog /Pages 1 0 R >>\nendobj\n\
             3 0 obj\n<< /Length {} /Filter /RunLengthDecode >>\nstream\n",
            encoded.len()
        )
        .into_bytes();
        body.extend_from_slice(&encoded);
        body.extend_from_slice(b"\nendstream\nendobj\ntrailer\n<< /Root 2 0 R >>\n");
        let document = Document::open(body).expect("the file is openable");
        let mut parms = Dictionary::new();
        parms.insert(
            Name::new(b"JBIG2Globals".to_vec()),
            Object::Reference(ObjectId::new(3, 0)),
        );
        let source = ImageStream {
            codec: Some(b"JBIG2Decode".to_vec()),
            parms: Some(parms),
            data: Arc::from(&[][..]),
        };
        // Neither answer is asked about: eight mebibytes of zeros are no JBIG2 segments, and what
        // is measured is how often the filter ran to send them.
        let _ = jbig2_bilevel(&document, &source, (1, 1), 1);
        let first = document.decoded_streams().misses;
        let _ = jbig2_bilevel(&document, &source, (1, 1), 1);
        assert_eq!(
            document.decoded_streams().misses,
            first,
            "the second image inflated the globals again"
        );
    }
}
