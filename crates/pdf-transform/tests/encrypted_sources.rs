//! Every verb that writes streams it read out of another document, from an AES-256 and an RC4
//! source, read back page by page.
//!
//! A [`Document`] holds every stream decrypted (ISO 32000-2 §7.6.2), so what a verb carries is
//! plaintext under a dictionary the source wrote for ciphertext. Three things in that dictionary
//! were the source's encryption and not its content, and each is checked on every route:
//!
//! - §7.3.8.2's `/Length` "indicates how many bytes of the PDF file are used for the stream's
//!   data", which in the source counted ciphertext;
//! - §7.4.10's `/Crypt` stage names an entry of the *source's* `/CF`, which the output does not
//!   hold (ADR 3685);
//! - a stream the source's decryption refused is held empty by the reader, and is refused by name
//!   rather than written empty (ADR 3685).
//!
//! The verbs are listed from `pdf_transform::Plan`: `merge`; `split`, whose selection is also
//! the extraction of a page; `pages`' reordering and rotation, which write through `merge`'s
//! engine; and `optimize`, through the serializer and through the linearised writer. `update`'s
//! insertion is `tests/update.rs`'s (ADR 3682), and the archive conversion's is
//! `pdf-archive-convert`'s `tests/encrypted_sources.rs`, over the same fixtures (ADR 5725).

#![expect(
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    reason = "test code: a fixture that cannot exercise the rule must fail loudly, and the \
              arithmetic is §7.6.3's own — byte counters XORed into a key, a sum of lengths"
)]

use std::ops::Not as _;

use pdf_syntax::Document;
use pdf_syntax::serialize::{ObjectStreams, Streams};
use pdf_transform::merge::{Input, MergePlan};
use pdf_transform::optimize::OptimizePlan;
use pdf_transform::pages::{Angle, Edit, PagesPlan};
use pdf_transform::range::Selection;
use pdf_transform::render::{ImageFormat, RenderPlan, Sizing};
use pdf_transform::split::{Pieces, SplitPlan};
use pdf_transform::{
    Budget, MemorySinks, Plan, Policy, Protect, Refusal, Report, Secret, Source, apply_protected,
};

#[path = "encrypted_sources/shared.rs"]
mod shared;
use shared::{
    FIRST, SECOND, every_stream_is_written_as_stated, read, texts, two_pages, under_aes, under_rc4,
    under_rc4_stating, with_own_crypt_filter,
};

/// Page `page` (counted from 1) of `bytes`, drawn at 72 dpi as a PPM.
fn draw(bytes: &[u8], page: usize) -> Vec<u8> {
    let sinks = MemorySinks::new();
    run(
        &Plan::Render(RenderPlan {
            source: 0,
            pages: page.to_string().parse::<Selection>().expect("a selection"),
            size: Sizing::Dpi(72.0),
            format: ImageFormat::Ppm,
            page_box: None,
            annotations: true,
            names: "page.ppm".parse().expect("a pattern"),
            strips: None,
        }),
        bytes,
        &sinks,
        None,
    )
    .expect("the page draws");
    sinks.into_outputs().pop().expect("one raster").1
}

/// Runs `plan` over `source`, protected where `protect` says.
fn run(
    plan: &Plan,
    source: &[u8],
    sinks: &MemorySinks,
    protect: Option<&Protect>,
) -> Result<Report, Refusal> {
    let source = Source::new(source.to_vec());
    apply_protected(
        plan,
        &[&source],
        sinks,
        &Policy::default(),
        &Budget::default(),
        protect,
    )
}

/// One verb as these tests drive it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verb {
    /// Both pages, through `merge`.
    Merge,
    /// One file per page, through `split`.
    Split,
    /// Page two alone, through `split`'s selection.
    Extract,
    /// Page two moved in front of page one, through `pages`.
    Reorder,
    /// Page one turned a quarter, through `pages`.
    Rotate,
    /// The serializer's own pass, through `optimize`.
    Optimize,
    /// `optimize`'s linearised writer.
    Linearize,
}

impl Verb {
    /// Every verb.
    const ALL: [Self; 7] = [
        Self::Merge,
        Self::Split,
        Self::Extract,
        Self::Reorder,
        Self::Rotate,
        Self::Optimize,
        Self::Linearize,
    ];

    /// The plan.
    fn plan(self) -> Plan {
        let selection = |pages: &str| pages.parse::<Selection>().expect("a selection");
        let optimize = |linearize| {
            Plan::Optimize(OptimizePlan {
                source: 0,
                names: "out.pdf".parse().expect("a pattern"),
                prune: true,
                object_streams: ObjectStreams::DEFAULT,
                streams: Streams::DEFAULT,
                linearize,
                images: None,
            })
        };
        let pages = |edit| {
            Plan::Pages(PagesPlan {
                source: 0,
                edits: vec![edit],
                names: "out.pdf".parse().expect("a pattern"),
            })
        };
        let split = |pages: &str, pieces| {
            Plan::Split(SplitPlan {
                source: 0,
                pages: selection(pages),
                pieces,
                names: "piece-%d.pdf".parse().expect("a pattern"),
            })
        };
        match self {
            Self::Merge => Plan::Merge(MergePlan {
                inputs: vec![Input {
                    source: 0,
                    pages: selection("1-2"),
                }],
                collate: false,
                information: Vec::new(),
                names: "out.pdf".parse().expect("a pattern"),
            }),
            Self::Split => split("1-2", Pieces::EachPage),
            Self::Extract => split("2", Pieces::Groups),
            Self::Reorder => pages(Edit::Move {
                pages: selection("2"),
                to: 1,
            }),
            Self::Rotate => pages(Edit::Rotate {
                angle: Angle::Absolute(90),
                pages: selection("1"),
            }),
            Self::Optimize => optimize(false),
            Self::Linearize => optimize(true),
        }
    }

    /// Each output's pages, as indices (from 1) of the source's pages.
    fn expected(self) -> Vec<Vec<usize>> {
        match self {
            Self::Merge | Self::Rotate | Self::Optimize | Self::Linearize => vec![vec![1, 2]],
            Self::Split => vec![vec![1], vec![2]],
            Self::Extract => vec![vec![2]],
            Self::Reorder => vec![vec![2, 1]],
        }
    }

    /// Whether each output page is drawn as the source page it came from: every verb but the
    /// rotation.
    fn draws_the_same(self) -> bool {
        self != Self::Rotate
    }
}

/// The protection an encrypted output is written under, opening on the empty user password.
fn protection() -> Protect {
    Protect::owner_only(Secret::from("output-owner".to_owned()))
}

/// Runs `verb` over `source` and checks every output page: it shows what its source page shows,
/// drawn the same where the verb does not change the drawing; every stream's `/Length` counts the
/// bytes the file holds for it; no stream of a clear output names a §7.4.10 crypt filter; and
/// nothing was repaired on reading it back.
fn check(verb: Verb, source: &[u8], protected: bool) {
    let protect = protected.then(protection);
    let sinks = MemorySinks::new();
    let report = run(&verb.plan(), source, &sinks, protect.as_ref())
        .unwrap_or_else(|refusal| panic!("{verb:?}: {refusal}"));
    let mut outputs = sinks.into_outputs();
    outputs.sort_by(|one, other| one.0.cmp(&other.0));
    let expected = verb.expected();
    assert_eq!(
        outputs.len(),
        expected.len(),
        "{verb:?}: the outputs, after {report:?}"
    );
    let words = [FIRST, SECOND];
    for ((name, bytes), pages) in outputs.iter().zip(&expected) {
        let shown: Vec<&str> = pages.iter().map(|page| words[page - 1]).collect();
        assert_eq!(texts(bytes), shown, "{verb:?} {name}: the pages' text");
        let document = read(bytes);
        assert_eq!(document.is_encrypted(), protected, "{verb:?} {name}");
        assert!(
            document.repairs().is_empty(),
            "{verb:?} {name}: read back with repairs {:?}",
            document.repairs()
        );
        if !protected {
            every_stream_is_written_as_stated(&verb, name, &document);
        }
        if verb.draws_the_same() {
            for (at, page) in pages.iter().enumerate() {
                assert!(
                    draw(bytes, at + 1) == draw(source, *page),
                    "{verb:?} {name}: page {} is drawn as the source's page {page}",
                    at + 1
                );
            }
        }
    }
}

/// ISO 32000-2 §7.3.8.2: "Every stream dictionary shall have a Length entry that indicates how
/// many bytes of the PDF file are used for the stream's data". An AES-256 source's streams are
/// held decrypted (§7.6.2), sixteen bytes of initialisation vector and the padding shorter than
/// its `/Length`; each verb writes them under a `/Length` that counts what it wrote.
#[test]
fn every_verb_carries_an_aes_source_into_a_clear_file() {
    let source = under_aes();
    for verb in Verb::ALL {
        check(verb, &source, false);
    }
}

/// The same from an RC4 source, whose ciphertext is as long as its plaintext: the route on which
/// a `/Length` copied from the source would happen to be right.
#[test]
fn every_verb_carries_an_rc4_source_into_a_clear_file() {
    let source = under_rc4();
    for verb in Verb::ALL {
        check(verb, &source, false);
    }
}

/// Into an encrypted output, which writes every stream under its own key (§7.6.2 on the way out).
#[test]
fn every_verb_that_protects_carries_both_sources_into_an_encrypted_file() {
    for source in [under_aes(), under_rc4()] {
        for verb in Verb::ALL {
            check(verb, &source, true);
        }
    }
}

/// ISO 32000-2 §7.4.10: the `Crypt` filter "allows the document-level security handler (see 7.6,
/// "Encryption") to determine which algorithms should be used to decrypt the input data", and
/// Table 14's `/Name` "shall correspond to an entry in the CF entry of the encryption
/// dictionary". The data every verb carries is already out of the source's crypt filter, and
/// the output's `/CF` is not the source's, so the stage goes and the output's own §7.6.2 decides
/// how the bytes are written. Kept, it names a filter a clear output does not define, and the
/// page reads back with no content.
#[test]
fn a_stream_s_own_crypt_filter_stays_with_its_source() {
    for source in [
        with_own_crypt_filter(&under_aes()),
        with_own_crypt_filter(&under_rc4()),
    ] {
        for verb in Verb::ALL {
            check(verb, &source, false);
        }
        for verb in Verb::ALL {
            check(verb, &source, true);
        }
    }
}

/// A stream §7.6's decryption refused is refused by name rather than carried empty.
///
/// Page one's content stream in an RC4 source states a `/Crypt` stage naming `/Secret`, which
/// Table 14's `/Name` "shall correspond to an entry in the CF entry of the encryption
/// dictionary": the source's `/CF` holds only `/StdCF`, so the reader holds the stream empty and
/// marks it, and writing it would replace the page's content with nothing. The same in a source
/// with no encryption dictionary at all.
#[test]
fn a_stream_whose_decryption_failed_is_refused_by_every_verb() {
    let undecryptable = "/Filter [/Crypt] /DecodeParms [<< /Name /Secret >>] ";
    for source in [
        under_rc4_stating(undecryptable),
        two_pages(undecryptable, &|_, data| data.to_vec(), "", Vec::new()),
    ] {
        assert_eq!(
            texts(&source),
            ["", SECOND],
            "the plant: the reader holds page one's stream empty"
        );
        // `Extract` takes page two alone and never reaches the stream.
        for verb in Verb::ALL.into_iter().filter(|verb| *verb != Verb::Extract) {
            let sinks = MemorySinks::new();
            let outcome = run(&verb.plan(), &source, &sinks, None);
            let said = match &outcome {
                Ok(report) => format!("{report:?}"),
                Err(refusal) => refusal.to_string(),
            };
            assert!(
                said.contains("decryption"),
                "{verb:?}: the refusal names the decryption: {said}"
            );
            // A refused write leaves what the sink was handed before the refusal — no
            // cross-reference section and no trailer — so only an output that reads back whole is
            // a file somebody could take for the source's pages.
            for (name, bytes) in sinks.into_outputs() {
                if Document::open(bytes.clone())
                    .is_ok_and(|document| document.repairs().is_empty())
                    .not()
                {
                    continue;
                }
                assert!(
                    !texts(&bytes).iter().any(String::is_empty),
                    "{verb:?} {name}: no page is written empty, after {said}"
                );
            }
        }
    }
}
