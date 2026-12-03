//! A walk over documents holds one document per thread only off `rayon`'s pool (ADR 3941,
//! ADR 4251).
//!
//! A corpus walk's documents were the items of a pool's `par_iter`. A pool thread that waits on
//! nested work does not block: `pdf_model`'s DCT decode, from one of the pool's threads, runs the
//! pool's queued jobs until its bands are done (`rayon::yield_now`), and the queued job it finds
//! can be the walk's next *document*, whose whole work then runs on top of the waiting frame.
//! `MAX_FORM_DEPTH`'s bound on stack is argued for one interpretation per thread, so a walk that
//! stacks documents has no bound but its own population; the write-side corpus walk overflowed
//! its stack so, seventy documents deep (ADR 4239).
//!
//! The witness here is the nesting itself, counted rather than inferred from a crash: each
//! document's work raises a count kept per thread while it runs and lowers it when it ends, and
//! the walk reports the highest count any thread reached. One document on a thread at a time is
//! one; a document begun on top of another is two or more. Each document is a single JPEG image,
//! decoded through [`pdf_model::image::filter_samples`] — the decode that waits inside `rayon`.
//!
//! Two walks of the same documents on the same two-thread pool, each document yielding to the pool
//! before it decodes: as a `par_iter`, which must stack (the control: a witness that never fires
//! would pass both walks and prove nothing, trap 13), and on [`pdf_model::own_threads::map`],
//! which must not.

#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: a fixture that does not open or decode, or a pool that cannot be built, \
              has found no defect in the walk"
)]

use std::cell::Cell;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};

use pdf_syntax::{Document, Object, ObjectId};
use rayon::prelude::{IntoParallelRefIterator as _, ParallelIterator as _};

/// A 48 by 200 grey JPEG from `libjpeg-turbo`'s `cjpeg`, as `banded_decodes.rs` reads it.
const PICTURE: &[u8] = include_bytes!("restart/grey_row.jpg");

/// The documents a walk is given: enough that the pool has documents queued while each decodes.
const DOCUMENTS: usize = 64;

thread_local! {
    /// How many documents this thread is inside now.
    static INSIDE: Cell<usize> = const { Cell::new(0) };
}

/// A document of one object, an image `XObject` whose stream is [`PICTURE`], with its
/// cross-reference table (§7.5.4) and trailer (§7.5.5).
fn one_picture() -> Vec<u8> {
    let mut file = b"%PDF-1.7\n".to_vec();
    let catalog_at = file.len();
    file.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    let pages_at = file.len();
    file.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n");
    let image_at = file.len();
    file.extend_from_slice(
        format!(
            "3 0 obj\n<< /Type /XObject /Subtype /Image /Width 48 /Height 200 \
             /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\n\
             stream\n",
            PICTURE.len()
        )
        .as_bytes(),
    );
    file.extend_from_slice(PICTURE);
    file.extend_from_slice(b"\nendstream\nendobj\n");
    let xref_at = file.len();
    let mut table = String::from("xref\n0 4\n0000000000 65535 f \n");
    for at in [catalog_at, pages_at, image_at] {
        let _ = writeln!(table, "{at:010} 00000 n ");
    }
    let _ = write!(
        table,
        "trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n{xref_at}\n%%EOF\n"
    );
    file.extend_from_slice(table.as_bytes());
    file
}

/// One document's work: a yield to the pool, then its image decoded, inside the per-thread count;
/// the highest count seen is kept in `deepest`.
///
/// The decode waits inside `rayon` as well, but whether a document is stolen onto it then is the
/// scheduler's to decide, so the control's hazard rests on the explicit `rayon::yield_now` before
/// it (review 2488's X03, ADR 4389). That yield finds a queued document every time: when the
/// first yield of the walk runs, no document has finished, and each thread has pushed the right
/// halves of its splits onto its deque before it reached its first document — a thread steals
/// another half only once its own is done — so at least one half, holding at least one document,
/// waits in a deque for `yield_now` to pop or steal.
fn decode_counted(bytes: &[u8], deepest: &AtomicUsize) {
    let inside = INSIDE.with(|inside| {
        inside.set(inside.get().saturating_add(1));
        inside.get()
    });
    deepest.fetch_max(inside, Ordering::Relaxed);
    // The wait a decode reaches inside the pool, made certain: on a pool thread this runs one
    // queued job, if there is one, on top of this document; off the pool it does nothing.
    let _ = rayon::yield_now();
    let document = Document::open(bytes.to_vec()).expect("the fixture opens");
    let Object::Stream(stream) = document.get(ObjectId::new(3, 0)) else {
        panic!("object 3 is the image's stream");
    };
    let samples = pdf_model::image::filter_samples(&document, &stream).expect("the JPEG decodes");
    drop(samples);
    INSIDE.with(|inside| inside.set(inside.get().saturating_sub(1)));
}

/// The pool both walks run on: two threads, as `pdf-transform`'s `nested_pools.rs` uses.
fn two_threads() -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("a pool of two threads")
}

/// The control: documents as a `par_iter`'s items stack on one another's threads — on every run,
/// because each document yields to the pool before it decodes ([`decode_counted`]).
#[test]
fn a_par_iter_walk_stacks_documents_on_a_waiting_thread() {
    let documents = vec![one_picture(); DOCUMENTS];
    let deepest = AtomicUsize::new(0);
    two_threads().install(|| {
        documents
            .par_iter()
            .for_each(|bytes| decode_counted(bytes, &deepest));
    });
    let deepest = deepest.into_inner();
    assert!(
        deepest >= 2,
        "a document's decode waited inside the pool and no other document ran on its thread \
         (deepest {deepest}): the witness cannot see the hazard it is for"
    );
}

/// The walk the corpus tests use: one document per thread, called from the pool or not.
#[test]
fn an_own_threads_walk_holds_one_document_per_thread() {
    let documents = vec![one_picture(); DOCUMENTS];
    let deepest = AtomicUsize::new(0);
    two_threads().install(|| {
        pdf_model::own_threads::map(
            &documents,
            2,
            || (),
            |(), _, bytes| decode_counted(bytes, &deepest),
        )
        .expect("the walk's threads start");
    });
    assert_eq!(deepest.into_inner(), 1, "a document ran on top of another");
}
