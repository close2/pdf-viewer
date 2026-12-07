//! What a drawing of `rendering-rules.pdf` (`fixtures::rendering_rules`) must show, mark by mark
//! (ADR 4810), here and on Windows.
//!
//! Each mark is where ECMA-388 clause 18 draws a figure otherwise than ISO 32000-2 paints it, so
//! each expectation is the standard's, not a reading of any drawing:
//!
//! - **The rule of no height**, `72 700 468 0 re f`. §10.7.4: "A shape shall be considered to
//!   touch a pixel if any portion of the pixel lies within or on the shape's boundary", so the
//!   device pixels the rule lies on are painted; section 18.1.4's "a shape with an area width of 0
//!   ... does not touch or cover any pixel centers" would leave the paper (review 2572 finding 1).
//!   Ink is asked for as a height: the column through the rule's middle carries at least
//!   [`RULE_HEIGHT`] of it, the height of one device pixel at the 600 dpi a job's fallback is drawn
//!   at most at (ADR 4545), whatever the device resolution the print was made at.
//! - **`m h S` under each cap**, 12 points wide. §8.5.3.2: a degenerate subpath is painted "only if
//!   round line caps have been specified, producing a filled circle centred at the single point";
//!   section 18.6.8 draws a closed one as "a circular dot with a diameter of the stroke thickness"
//!   whatever the caps (finding 2). The butt and the square caps' points are paper, the round
//!   cap's is ink.
//! - **The mitred rectangle `m l l l l h`**, 24 points wide under a limit of 10. §8.4.3.5 mitres a
//!   right angle, whose ratio is √2, at every corner, the start's included, since the `h` adds a
//!   segment of no length that turns no join; section 18.6.7.3 joins across that segment "with an
//!   implied `StrokeMiterLimit` attribute value of 1.0" (finding 3), which would cut the start's
//!   corner at 12·√2 ≈ 16.97 points along its diagonal. A point 10 points out along both axes, 20
//!   points along that diagonal's sum, is inside §8.4.3.5's mitre and outside the cut one; the
//!   rectangle's opposite corner, which both rules mitre, is the control.

use pdf_render::Raster;

/// The resolution the marks are read at.
pub(crate) const DPI: f32 = 600.0;

/// The page's height in points (Letter), for the y-down raster.
pub(crate) const PAGE_HEIGHT: f32 = 792.0;

/// The least ink, in points of height, the column through the rule's middle carries: one device
/// pixel at 600 dpi.
pub(crate) const RULE_HEIGHT: f32 = 72.0 / 600.0;

/// The most any channel of an inked pixel may be: black ink, its edges' coverage aside.
const INK: u8 = 64;
/// The least every channel of a paper pixel must be.
const PAPER: u8 = 224;

/// What a mark must show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Expect {
    /// Every pixel of the square is ink.
    Ink,
    /// Every pixel of the square is paper.
    Paper,
    /// The column through the centre carries at least [`RULE_HEIGHT`] of ink within the square.
    Rule,
}

/// A square of `half` points either side of `centre`, in default user space, and what it shows.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mark {
    pub(crate) what: &'static str,
    pub(crate) centre: (f32, f32),
    pub(crate) half: f32,
    pub(crate) expect: Expect,
}

/// The marks, in the order the page draws them.
pub(crate) const MARKS: [Mark; 6] = [
    Mark {
        what: "the rule of no height, painted as the pixels it lies on (§10.7.4)",
        centre: (306.0, 700.0),
        half: 2.0,
        expect: Expect::Rule,
    },
    Mark {
        what: "m h S under a butt cap, painted as nothing (§8.5.3.2)",
        centre: (150.0, 600.0),
        half: 7.0,
        expect: Expect::Paper,
    },
    Mark {
        what: "m h S under a round cap, a filled circle 12 points across (§8.5.3.2)",
        centre: (300.0, 600.0),
        half: 2.0,
        expect: Expect::Ink,
    },
    Mark {
        what: "m h S under a projecting square cap, painted as nothing (§8.5.3.2)",
        centre: (450.0, 600.0),
        half: 7.0,
        expect: Expect::Paper,
    },
    Mark {
        what: "the mitre at the corner the h closes (§8.4.3.5)",
        centre: (140.0, 290.0),
        half: 0.5,
        expect: Expect::Ink,
    },
    Mark {
        what: "the mitre at the opposite corner, the control",
        centre: (460.0, 510.0),
        half: 0.5,
        expect: Expect::Ink,
    },
];

/// Each mark `raster` — the page drawn at [`DPI`] — does not show, said.
pub(crate) fn failures(raster: &Raster) -> Vec<String> {
    let scale = DPI / 72.0;
    let width = usize::try_from(raster.width).unwrap_or(0);
    let height = usize::try_from(raster.height).unwrap_or(0);
    // A pixel index of a box inside a Letter page drawn at 600 dpi: finite and non-negative.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a coordinate of a box on the page, clamped at zero"
    )]
    let pixel = |value: f32| (value * scale).max(0.0).round() as usize;
    let channels = |x: usize, y: usize| -> Option<[u8; 3]> {
        let at = y.checked_mul(width)?.checked_add(x)?.checked_mul(4)?;
        raster.data.get(at..at.checked_add(3)?)?.try_into().ok()
    };
    let mut failures = Vec::new();
    for mark in MARKS {
        let (x, y) = mark.centre;
        let (left, right) = (pixel(x - mark.half), pixel(x + mark.half));
        let (top, bottom) = (
            pixel(PAGE_HEIGHT - y - mark.half),
            pixel(PAGE_HEIGHT - y + mark.half),
        );
        if right > width || bottom > height || left >= right || top >= bottom {
            failures.push(format!("{}: off the page", mark.what));
            continue;
        }
        let failed = match mark.expect {
            Expect::Ink | Expect::Paper => {
                let mut worst: Option<[u8; 3]> = None;
                for row in top..bottom {
                    for column in left..right {
                        let Some(seen) = channels(column, row) else {
                            continue;
                        };
                        let bad = match mark.expect {
                            Expect::Ink => seen.iter().any(|channel| *channel > INK),
                            Expect::Paper | Expect::Rule => {
                                seen.iter().any(|channel| *channel < PAPER)
                            }
                        };
                        if bad && worst.is_none() {
                            worst = Some(seen);
                        }
                    }
                }
                worst.map(|seen| format!("{}: a pixel is {seen:?}", mark.what))
            }
            Expect::Rule => {
                let column = pixel(x);
                let ink: f32 = (top..bottom)
                    .filter_map(|row| channels(column, row))
                    .map(|seen| {
                        let darkest = seen.iter().copied().min().unwrap_or(255);
                        f32::from(u8::MAX.saturating_sub(darkest)) / 255.0
                    })
                    .sum::<f32>()
                    / scale;
                (ink < RULE_HEIGHT).then(|| {
                    format!(
                        "{}: {ink:.3} points of ink, below {RULE_HEIGHT:.3}",
                        mark.what
                    )
                })
            }
        };
        if let Some(failure) = failed {
            failures.push(failure);
        }
    }
    failures
}
