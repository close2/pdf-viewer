//! Text as ECMA-388 section 12.1's `<Glyphs>` runs over fonts rebuilt from the oracle's outlines
//! (ADR 4422 points 1 and 3).
//!
//! # Which fills become glyphs
//!
//! The list holds glyphs as fills of shared outlines; the interpretation's side table
//! ([`GlyphMark`]) says which fill is which glyph, by the outline's `Arc` and the fill's transform.
//! A fill the table names, painted in a solid colour or a shading with no soft mask and the
//! nonzero rule (§9.2.3's glyph fill), with an invertible transform and an outline the font holds
//! (`font::carried`), is a glyph of a run; any other fill — a Type 3 glyph's own commands, a
//! glyph under a mask, an outline the format does not hold, a shading no brush states — stays the
//! path it was, and [`GlyphsAsPaths`] counts it by reason (ADR 4480).
//!
//! A solid colour is the run's `Fill` attribute. A shaded glyph is painted by the `<Path>` its fill
//! is written as, with the brush a path takes (ADR 4509), and joins a run that states the text for
//! search and selection as a trace, filled black at an opacity no eight-bit pixel shows: section
//! 12.2 lets a run take any brush, but Windows' XPS print path printed a run's text and dropped its
//! gradient brush, so the brush stays on the path (ADR 4877, which replaces ADR 4746's brush in
//! `<Glyphs.Fill>`), and it dropped a run with no `Fill`, which section 12.1 gives "no visible
//! effect", text and all (ADR 4898).
//!
//! # How a run places its glyphs
//!
//! A run is consecutive glyph fills of one font, fill and clip chain whose transforms share
//! their linear part `A` and whose origins lie along `A`'s x axis in increasing order. Its
//! `RenderTransform` is `A` with y flipped (a font's y axis points up and section 12.1's down),
//! divided by `FontRenderingEmSize`, which is the power of two nearest `A`'s scale so that the
//! division is exact; the first origin is the transform's offset, and each `Indices` advance is
//! the next glyph's origin along the baseline in hundredths of an em, unrounded — section 12.1.3:
//! "the advance MUST be calculated as the exact unrounded origin of the subsequent glyph minus the
//! sum of the calculated (that is, rounded) advance widths of the preceding glyphs" [M5.6]. A glyph
//! joins a run only where the origin the reader computes back lies within `PLACEMENT_BOUND`
//! device pixels of the list's, and section 12.1.3's "The advance MUST be 0 or greater" [M5.26]
//! ends a run at a glyph that steps back, as Table 18–1's 5 000 glyphs of a `<Glyphs>` element ends
//! one at the next (`MOST_GLYPHS_PER_RUN`).
//!
//! # How a run carries its text
//!
//! `UnicodeString` is the glyphs' readback in order, and `Indices` maps it in clusters (section
//! 12.1.3): a glyph whose readback is `k` UTF-16 code units opens a cluster `(k:1)`, and a glyph
//! that read back nothing joins the cluster before it, since "Cluster maps that specify 0:n or n:0
//! mappings are invalid". A run whose first glyph read back nothing holds only such glyphs and
//! states no `UnicodeString`, which section 12.1 allows where `Indices` names every glyph.

use std::collections::{HashMap, VecDeque};
use std::fmt::Write as _;
use std::hash::{Hash as _, Hasher as _};
use std::sync::Arc;

use pdf_render::{Command, FillRule, GlyphMark, Paint, Transform};

use super::font::{self, FontGlyph};
use super::markup::matrix;
use super::names;
use super::tiles::TiledRegion;

/// How far, in device pixels at the job's resolution, the origin a reader computes for a glyph of
/// a run may lie from the list's: a ten-thousandth of a pixel moves an edge pixel's coverage by
/// 0.0255 of a level, far inside check 3's one level (ADR 4448).
pub(crate) const PLACEMENT_BOUND: f64 = 1.0e-4;

/// ECMA-388 section 18.2's Table 18–1: "Number of glyphs per \<Glyphs> element", 5 000, the most a
/// run holds (ADR 4784).
pub(crate) const MOST_GLYPHS_PER_RUN: usize = 5_000;

/// Why a glyph the side table names was not written as a glyph of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GlyphAsPath {
    /// Its outline has an open subpath, or a coordinate past ±1 023 ems, which a Type 2
    /// charstring does not hold as it stands (`font::carried`).
    OutlineNotCarried,
    /// Its font already holds 65 535 glyphs, the OpenType `maxp` table's most.
    FontFull,
    /// It is filled with a tiling pattern whose tile is narrower than `tiles::SMALLEST_TILE`
    /// device pixels, ECMA-388 section 18.7.1's "nearly zero", so the pattern stays its tiles under
    /// the glyph's clip (ADR 4982).
    TileUnderTheBound,
    /// Its fill is not a glyph fill section 12.1 states: a soft mask, a singular transform, a
    /// shading no brush states, or a fill no command of the written list carries (one inside an
    /// oracle's region, or one the interpretation wrapped into something else).
    NotAGlyphFill,
}

/// The glyphs of a job written as paths rather than runs, by reason.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GlyphsAsPaths {
    /// Glyphs written in runs.
    pub in_runs: usize,
    /// Glyphs the side table named that stayed paths or pixels, by reason and page.
    pub as_paths: Vec<(usize, GlyphAsPath, usize)>,
}

/// One glyph a page's fill stands for.
#[derive(Debug, Clone)]
pub(crate) struct GlyphUse {
    font: usize,
    glyph: u16,
    text: String,
    /// The glyph's stroke, by [`stroke_key`], where its mode also strokes it (ADR 5061).
    stroke: Option<usize>,
}

impl GlyphUse {
    /// The glyph's stroke, by [`stroke_key`], where its mode strokes it as well as filling it.
    pub(crate) fn stroke(&self) -> Option<usize> {
        self.stroke
    }
}

/// A glyph stroked by §9.3.6's rendering mode (1, 2, 5 or 6), whose text a run states beside its
/// stroke where no run took its fill (ADR 5061): the glyph, and its outline and transform as the
/// mark states them, which place a trace run as a fill's would.
#[derive(Debug, Clone)]
pub(crate) struct StrokedGlyph {
    pub(crate) glyph: GlyphUse,
    pub(crate) outline: Arc<pdf_render::Path>,
    pub(crate) transform: Transform,
}

impl StrokedGlyph {
    /// The fill no command makes, black and unmasked, inside `clip`: what a trace run measures the
    /// glyph by, as it measures a shaded glyph's fill.
    pub(crate) fn fill(&self, clip: Option<pdf_render::ClipId>) -> Command {
        Command::Fill {
            path: Arc::clone(&self.outline),
            transform: self.transform,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(pdf_render::Color::BLACK),
            clip,
            mask: None,
            blend: pdf_render::BlendMode::Normal,
        }
    }
}

/// A stroked glyph's key: the address of the path its stroke strokes, which the interpretation
/// made for that one glyph (`GlyphMark::stroke`).
pub(crate) fn stroke_key(path: &Arc<pdf_render::Path>) -> usize {
    Arc::as_ptr(path) as usize
}

/// The side table of one page, keyed by the fill it names.
#[derive(Debug, Default, Clone)]
pub(crate) struct PageGlyphs {
    uses: HashMap<(usize, [u32; 6]), VecDeque<GlyphUse>>,
    /// Marks named, and those the font refused.
    pub(crate) named: usize,
    pub(crate) refused: Vec<GlyphAsPath>,
    /// The glyphs (ADR 4981) and the other paths (ADR 5031) filled with a tiling pattern, in the
    /// order of the first command of their tiles.
    pub(crate) tiled: Vec<TiledRegion>,
    /// The stroked glyphs whose text no run has stated yet, by [`stroke_key`] (ADR 5061).
    stroked: HashMap<usize, StrokedGlyph>,
    /// Their keys in the order of the marks, for those stated last (ADR 5061).
    stroke_order: Vec<usize>,
}

fn key(outline: &Arc<pdf_render::Path>, transform: Transform) -> (usize, [u32; 6]) {
    let Transform { a, b, c, d, e, f } = transform;
    (
        Arc::as_ptr(outline) as usize,
        [a, b, c, d, e, f].map(f32::to_bits),
    )
}

impl PageGlyphs {
    /// The glyph `command` stands for, taken from the table, where it is a glyph fill a run can
    /// carry; `peek` leaves it in the table.
    pub(crate) fn glyph_of(&mut self, command: &Command, peek: bool) -> Option<GlyphUse> {
        let Command::Fill {
            path,
            transform,
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(_) | Paint::Shading(_),
            mask: None,
            ..
        } = command
        else {
            return None;
        };
        if transform.determinant() == 0.0 {
            return None;
        }
        let queue = self.uses.get_mut(&key(path, *transform))?;
        if peek {
            queue.front().cloned()
        } else {
            queue.pop_front()
        }
    }

    /// Adds `mark`'s stroke, where its mode strokes, as `used`'s (ADR 5061).
    fn note_stroke(&mut self, mark: &GlyphMark, used: &GlyphUse) {
        if let Some(stroke) = &mark.stroke {
            self.stroked.insert(
                stroke_key(stroke),
                StrokedGlyph {
                    glyph: used.clone(),
                    outline: Arc::clone(&mark.outline),
                    transform: mark.transform,
                },
            );
            self.stroke_order.push(stroke_key(stroke));
        }
    }

    /// The stroked glyph whose stroke strokes `path`, taken from the table where no run has stated
    /// its text (ADR 5061).
    pub(crate) fn stroked_glyph_of(
        &mut self,
        path: &Arc<pdf_render::Path>,
    ) -> Option<StrokedGlyph> {
        self.stroked.remove(&stroke_key(path))
    }

    /// Notes that a run stated a glyph's text by its fill, so that its stroke states it no more.
    pub(crate) fn carried(&mut self, stroke: Option<usize>) {
        if let Some(stroke) = stroke {
            self.stroked.remove(&stroke);
        }
    }

    /// Takes the stroked glyphs whose text no run stated beside their fill or their stroke, in the
    /// order of their marks: a stroke inside a region the oracle draws, or one whose tiles were kept.
    pub(crate) fn strokes_left(&mut self) -> Vec<(usize, StrokedGlyph)> {
        let order = std::mem::take(&mut self.stroke_order);
        order
            .into_iter()
            .filter_map(|stroke| Some((stroke, self.stroked.remove(&stroke)?)))
            .collect()
    }

    /// The glyph a tiled glyph's mark stands for, taken from the table: no command fills its
    /// outline, so it is found by the mark's own outline and transform (ADR 4981).
    pub(crate) fn tiled_glyph_of(&mut self, tiled: &TiledRegion) -> Option<GlyphUse> {
        if !tiled.glyph {
            return None;
        }
        self.uses
            .get_mut(&key(&tiled.outline, tiled.transform))?
            .pop_front()
    }
}

impl PageGlyphs {
    /// Adds the page's tiled path fills (ADR 5031) to [`Self::tiled`], which stays in the order of
    /// the first command of each region's tiles.
    pub(crate) fn add_tiled_fills(&mut self, fills: &[pdf_render::TiledFill]) {
        self.tiled.extend(fills.iter().map(|fill| TiledRegion {
            outline: Arc::clone(&fill.outline),
            transform: fill.transform,
            part: fill.part.clone(),
            glyph: false,
            tiling: Arc::clone(&fill.tiling),
        }));
        self.tiled
            .sort_by_key(|region| region.tiling.commands.start);
    }
}

/// One font of the job as it is collected.
struct Collecting {
    glyphs: Vec<FontGlyph>,
    texts: Vec<Option<String>>,
    by_code: HashMap<u32, Vec<u16>>,
}

/// The job's rebuilt fonts: each one's part name and bytes, obfuscated.
#[derive(Debug, Default)]
pub(crate) struct JobFonts {
    pub(crate) parts: Vec<(String, Vec<u8>)>,
}

/// Collects every page's glyphs into one font per PDF font of the job (ADR 4422 point 1's "subset
/// to the glyphs the job uses"), and each page's table of the fills that are those glyphs.
pub(crate) fn collect(pages: &[&[GlyphMark]]) -> (JobFonts, Vec<PageGlyphs>) {
    let mut fonts: Vec<Collecting> = Vec::new();
    let mut by_key: HashMap<u64, usize> = HashMap::new();
    let mut tables = Vec::with_capacity(pages.len());
    for marks in pages {
        let mut table = PageGlyphs {
            named: marks.len(),
            ..PageGlyphs::default()
        };
        for mark in *marks {
            if let Some(tiling) = &mark.tiling {
                table.tiled.push(TiledRegion {
                    outline: Arc::clone(&mark.outline),
                    transform: mark.transform,
                    part: pdf_render::TiledPart::Fill(FillRule::NonZero),
                    glyph: true,
                    tiling: Arc::clone(tiling),
                });
            }
            if !font::carried(&mark.outline) {
                table.refused.push(GlyphAsPath::OutlineNotCarried);
                continue;
            }
            let index = *by_key.entry(mark.font).or_insert_with(|| {
                fonts.push(Collecting {
                    glyphs: Vec::new(),
                    texts: Vec::new(),
                    by_code: HashMap::new(),
                });
                fonts.len().saturating_sub(1)
            });
            let Some(font) = fonts.get_mut(index) else {
                continue;
            };
            // One code, one outline, within one font; a second outline under a code (a font the
            // interpretation reloaded at the same address) is a glyph of its own.
            let known = font.by_code.get(&mark.code).and_then(|ids| {
                ids.iter().copied().find(|id| {
                    font.glyphs
                        .get(usize::from(*id).saturating_sub(1))
                        .is_some_and(|glyph| *glyph.outline == *mark.outline)
                })
            });
            let glyph = if let Some(id) = known {
                id
            } else {
                if font.glyphs.len().saturating_add(1) >= font::MOST_GLYPHS {
                    table.refused.push(GlyphAsPath::FontFull);
                    continue;
                }
                font.glyphs.push(FontGlyph {
                    outline: Arc::clone(&mark.outline),
                    advance: mark.advance,
                    character: None,
                });
                font.texts.push(Some(mark.text.clone()));
                let id = u16::try_from(font.glyphs.len()).unwrap_or(u16::MAX);
                font.by_code.entry(mark.code).or_default().push(id);
                id
            };
            // ADR 4422 point 1: a `cmap` entry only where the text layer gives the glyph one
            // character, every time it is shown.
            if let Some(slot) = font.texts.get_mut(usize::from(glyph).saturating_sub(1))
                && slot.as_deref() != Some(mark.text.as_str())
            {
                *slot = None;
            }
            let used = GlyphUse {
                font: index,
                glyph,
                text: mark.text.clone(),
                stroke: mark.stroke.as_ref().map(stroke_key),
            };
            table.note_stroke(mark, &used);
            if mark.filled {
                table
                    .uses
                    .entry(key(&mark.outline, mark.transform))
                    .or_default()
                    .push_back(used);
            }
        }
        tables.push(table);
    }
    let mut job = JobFonts::default();
    for (index, mut collected) in fonts.into_iter().enumerate() {
        for (glyph, text) in collected.glyphs.iter_mut().zip(&collected.texts) {
            let mut characters = text.as_deref().unwrap_or_default().chars();
            glyph.character = match (characters.next(), characters.next()) {
                (Some(one), None) => Some(one),
                _ => None,
            };
        }
        let mut bytes = font::build(
            &format!("PrintFont{}", index.saturating_add(1)),
            &collected.glyphs,
        );
        // The font's place in the job, never `GlyphMark::font`, which is an address and differs
        // from run to run (ADR 4510).
        let guid = guid(&bytes, index);
        font::obfuscate(&mut bytes, guid);
        job.parts
            .push((names::font(&font::part_segment(guid)), bytes));
    }
    (job, tables)
}

/// Section 9.1.7.3 step 1's 128-bit number, "Instead of a true GUID, a 128-bit random number MAY
/// be used": two hashes of the font and its place in the job, so that one job writes the same
/// bytes every time.
fn guid(font: &[u8], place: usize) -> [u8; 16] {
    let mut out = [0_u8; 16];
    for (half, salt) in out.chunks_mut(8).zip([0x5eed_usize, place]) {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        salt.hash(&mut hasher);
        font.hash(&mut hasher);
        half.copy_from_slice(&hasher.finish().to_be_bytes());
    }
    out
}

/// How a run is filled: by section 12.1's `Fill` attribute, or not at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RunFill {
    /// The attribute's text: a colour, `#AARRGGBB` or `ContextColor`.
    Colour(String),
    /// A trace: the run states its glyphs' text and positions, filled black at
    /// [`TRACE_OPACITY`], and each glyph is painted by the `<Path>` its shaded fill is written as,
    /// beside the run (ADRs 4877, 4898).
    Trace,
    /// No `Fill` attribute: the run's `<Glyphs.Fill>` property element holds a tiled glyph's
    /// `VisualBrush`, which the writer states after the run's attributes (ADR 5030's probe).
    Brush,
}

/// The opacity of a run that carries text its glyphs' paths paint (ADR 4898): 1/512.
///
/// Section 12.1 gives a run with no `Fill` "no visible effect", and Microsoft Print to PDF drops
/// such a run, text and all (CI run 47801010719). Under section 18.5's painter's model a run
/// filled black at opacity `o` turns a pixel `below` of coverage `c` into
/// `(1 − o·c)·below + o·c·0`, a change of `o·c·below`, at most `o`; at 1/512 that is under half of
/// one level of 255 (1/510), so no eight-bit pixel moves by more than its own rounding.
pub(crate) const TRACE_OPACITY: f32 = 1.0 / 512.0;

/// A run being gathered.
#[derive(Debug)]
pub(crate) struct Run {
    font: usize,
    linear: [f32; 4],
    origin: [f64; 2],
    em: f64,
    fill: RunFill,
    alpha: f32,
    has_text: bool,
    /// Each glyph: its index, its origin along the baseline in ems, its readback.
    glyphs: Vec<(u16, f64, String)>,
}

/// The power of two nearest the square root of `|det|`: an em size by which dividing the
/// transform is exact.
fn em_size(linear: [f32; 4]) -> Option<f64> {
    let [a, b, c, d] = linear.map(f64::from);
    let det = (a * d - b * c).abs();
    if !det.is_normal() {
        return None;
    }
    let exponent = (det.sqrt().log2().round()).clamp(-60.0, 60.0);
    Some(exponent.exp2())
}

/// Whether `text` can stand in an XML attribute: XML 1.0's `Char` production.
fn xml_safe(text: &str) -> bool {
    text.chars().all(|c| {
        matches!(c, '\t' | '\n' | '\r') || (c >= ' ' && !matches!(c, '\u{FFFE}' | '\u{FFFF}'))
    })
}

/// The coordinate space a run begun by a glyph under `transform` is drawn in: its
/// `FontRenderingEmSize` and its `RenderTransform`, which is `transform`'s linear part with y
/// flipped and divided by the em size, at `transform`'s offset.
pub(crate) fn run_space(transform: Transform) -> Option<(f64, Transform)> {
    let linear = [transform.a, transform.b, transform.c, transform.d];
    let em = em_size(linear)?;
    // `em` is a power of two, so each quotient is exact.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a power of two between 2^-60 and 2^60, exact in f32"
    )]
    let em32 = em as f32;
    let [m11, m12, m21, m22] = linear;
    Some((
        em,
        Transform::new(
            m11 / em32,
            m12 / em32,
            -m21 / em32,
            -m22 / em32,
            transform.e,
            transform.f,
        ),
    ))
}

impl Run {
    /// A run of `glyph`, filled by `command`: `fill` is how the writer states the command's paint
    /// in the run's space ([`run_space`]), and `alpha` the run's `Opacity`.
    pub(crate) fn start(
        glyph: GlyphUse,
        command: &Command,
        fill: RunFill,
        alpha: f32,
    ) -> Option<Self> {
        let Command::Fill { transform, .. } = command else {
            return None;
        };
        let linear = [transform.a, transform.b, transform.c, transform.d];
        let em = em_size(linear)?;
        let text = if xml_safe(&glyph.text) {
            glyph.text
        } else {
            String::new()
        };
        Some(Self {
            font: glyph.font,
            linear,
            origin: [f64::from(transform.e), f64::from(transform.f)],
            em,
            fill,
            alpha,
            has_text: !text.is_empty(),
            glyphs: vec![(glyph.glyph, 0.0, text)],
        })
    }

    /// Adds `glyph` filled by `command` where it continues this run; else hands it back. `fill`
    /// and `alpha` are the command's paint stated in this run's space ([`Self::space`]).
    pub(crate) fn extend(
        &mut self,
        glyph: GlyphUse,
        command: &Command,
        (fill, alpha): (&RunFill, f32),
        device_scale: f64,
    ) -> Result<(), GlyphUse> {
        let Command::Fill { transform, .. } = command else {
            return Err(glyph);
        };
        let text = if xml_safe(&glyph.text) {
            glyph.text.clone()
        } else {
            String::new()
        };
        if glyph.font != self.font
            || self.glyphs.len() >= MOST_GLYPHS_PER_RUN
            || [transform.a, transform.b, transform.c, transform.d].map(f32::to_bits)
                != self.linear.map(f32::to_bits)
            || *fill != self.fill
            || alpha.to_bits() != self.alpha.to_bits()
            || (!self.has_text && !text.is_empty())
        {
            return Err(glyph);
        }
        let [a, b, c, d] = self.linear.map(f64::from);
        let dx = f64::from(transform.e) - self.origin[0];
        let dy = f64::from(transform.f) - self.origin[1];
        let det = a * d - b * c;
        let along = (d * dx - c * dy) / det;
        let last = self.glyphs.last().map_or(0.0, |(_, at, _)| *at);
        if along.is_nan() || along < last {
            return Err(glyph);
        }
        // The origin the reader computes: the first one plus `A` applied along the baseline.
        let off = [
            self.origin[0] + a * along - f64::from(transform.e),
            self.origin[1] + b * along - f64::from(transform.f),
        ];
        if off[0].hypot(off[1]) * device_scale > PLACEMENT_BOUND {
            return Err(glyph);
        }
        self.glyphs.push((glyph.glyph, along, text));
        Ok(())
    }

    /// The space the run is drawn in, [`run_space`] of its first glyph.
    pub(crate) fn space(&self) -> Option<Transform> {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the list's own f32 translation, widened and narrowed"
        )]
        let origin = self.origin.map(|at| at as f32);
        let [m11, m12, m21, m22] = self.linear;
        run_space(Transform::new(m11, m12, m21, m22, origin[0], origin[1])).map(|(_, space)| space)
    }

    /// How many glyphs the run holds.
    pub(crate) fn len(&self) -> usize {
        self.glyphs.len()
    }

    /// The font the run is drawn in.
    pub(crate) fn font(&self) -> usize {
        self.font
    }

    /// The run as a `<Glyphs>` element whose `FontUri` is `font_reference`, the font part's
    /// relative-path reference from the page (`names::reference`).
    pub(crate) fn markup(&self, font_reference: &str) -> String {
        // The run began only where its first glyph's transform has a space, and this is that
        // transform again: the linear part kept, the origin its own `f32` offset widened when the
        // run began and narrowed back without change.
        let render = matrix(self.space().unwrap_or(Transform::IDENTITY));
        let mut indices = String::new();
        let mut unicode = String::new();
        let mut clusters: Vec<(usize, usize)> = Vec::new();
        for (_, _, text) in &self.glyphs {
            let units = text.encode_utf16().count();
            if units > 0 || clusters.is_empty() {
                clusters.push((units, 1));
            } else if let Some(last) = clusters.last_mut() {
                last.1 = last.1.saturating_add(1);
            }
            unicode.push_str(text);
        }
        let mut cluster = clusters.iter();
        let mut left_in_cluster = 0_usize;
        for (index, (glyph, at, _)) in self.glyphs.iter().enumerate() {
            if index > 0 {
                indices.push(';');
            }
            if left_in_cluster == 0
                && let Some((units, count)) = cluster.next()
            {
                left_in_cluster = *count;
                if self.has_text && (*units, *count) != (1, 1) {
                    let _ = write!(indices, "({units}:{count})");
                }
            }
            left_in_cluster = left_in_cluster.saturating_sub(1);
            let _ = write!(indices, "{glyph}");
            if let Some((_, next, _)) = self.glyphs.get(index.saturating_add(1)) {
                // Normalised so that a zero step is never written as "-0".
                let advance = (next - at) * 100.0 + 0.0;
                let _ = write!(indices, ",{advance}");
            }
        }
        let mut out = format!(
            "<Glyphs FontUri=\"{font_reference}\" FontRenderingEmSize=\"{}\" OriginX=\"0\" OriginY=\"0\" \
             RenderTransform=\"{render}\"",
            self.em
        );
        match &self.fill {
            RunFill::Colour(colour) => {
                let _ = write!(out, " Fill=\"{colour}\"");
                if self.alpha < 1.0 {
                    let _ = write!(out, " Opacity=\"{}\"", self.alpha);
                }
            }
            RunFill::Trace => {
                let _ = write!(out, " Fill=\"#FF000000\" Opacity=\"{TRACE_OPACITY}\"");
            }
            RunFill::Brush => {}
        }
        if self.has_text {
            out.push_str(" UnicodeString=\"");
            if unicode.starts_with('{') {
                out.push_str("{}");
            }
            escape_into(&mut out, &unicode);
            out.push('"');
        }
        let _ = write!(out, " Indices=\"{indices}\"");
        out.push_str("/>");
        out
    }
}

/// XML attribute escaping, with the three whitespace characters an attribute would otherwise
/// normalise to spaces written as references.
fn escape_into(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            other => out.push(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use pdf_render::paint::{BlendMode, Color, Paint};
    use pdf_render::{Command, FillRule, Path, Transform};

    use super::{GlyphUse, MOST_GLYPHS_PER_RUN, Run, RunFill};

    fn glyph_at(x: f32) -> Command {
        Command::Fill {
            path: Arc::new(Path::new()),
            transform: Transform::new(10.0, 0.0, 0.0, 10.0, x, 50.0),
            fill_rule: FillRule::NonZero,
            paint: Paint::Solid(Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            }),
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        }
    }

    fn glyph() -> GlyphUse {
        GlyphUse {
            font: 0,
            glyph: 1,
            text: "a".to_owned(),
            stroke: None,
        }
    }

    /// ECMA-388 section 18.2's Table 18–1: a consumer is recommended to hold 5 000 glyphs of a
    /// `<Glyphs>` element, and a producer "SHOULD produce only `OpenXPS` Documents that stay within
    /// these implementation limits" \[S11.8]; a consumer past its own "MUST instantiate an error
    /// condition" \[M11.5], which loses the page. So a run ends at the 5 000th glyph.
    #[test]
    fn a_run_ends_at_table_18_1s_five_thousand_glyphs() {
        let fill = RunFill::Colour("#FF000000".to_owned());
        let mut run = Run::start(glyph(), &glyph_at(0.0), fill.clone(), 1.0).expect("a run");
        let mut held = 1_usize;
        for step in 1_u16..=5_000 {
            if run
                .extend(glyph(), &glyph_at(f32::from(step) * 5.0), (&fill, 1.0), 1.0)
                .is_err()
            {
                break;
            }
            held += 1;
        }
        assert_eq!(held, MOST_GLYPHS_PER_RUN);
        assert_eq!(run.len(), MOST_GLYPHS_PER_RUN);
    }
}
