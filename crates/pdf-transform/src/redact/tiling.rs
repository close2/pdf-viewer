//! A §8.7.3 tiling pattern's cell under a redaction region, ISO 32000-2 §8.7.3.1 and §12.5.6.23.
//!
//! A path filled or stroked with a tiling pattern is cut like any other, and the cut removes the
//! painted *area* in the region; a glyph drawn in one is removed with its code, and its area goes
//! with it (ADR 3963). The marks the area showed there are not the path's, though: they
//! are the pattern cell's, a content stream of its own, and a cut that leaves them in that stream
//! has hidden them by a clip — which §12.5.6.23 forbids for an image outright: "clipping or image
//! masks shall not be used to hide that data". So the cell is entered (2324-D01, ADR 3946).
//!
//! **Where the cell is drawn.** §8.7.3.1 gives the pattern matrix as the map from pattern space to
//! "the default coordinate space of the pattern's parent content stream", and Table 75 places a
//! copy of the cell at every multiple of `/XStep` and `/YStep` in pattern space. The tiles this
//! removal reads are the ones whose `/BBox` meets both the painted area (the path's box, narrowed
//! by the clip) and the region.
//!
//! **What is removed and what refuses.** A cell is one stream, drawn at every tile, so it can be
//! edited for the region only where one tile is all the painted area shows of it:
//!
//! - a cell drawn **once** in the painted area has its images' samples under the region destroyed
//!   in place, as a page's are ([`super::Walk::plan_image_clear`]); its own paths meeting the
//!   region, or an image another page also draws, would need the cell rewritten for this page, which
//!   this removal does not do, and refuse the page by name;
//! - a cell drawn **more than once** whose images the region meets refuses the page: one image
//!   object cannot be destroyed under the region and kept in the tiles outside it. A cell holding
//!   only paths is the pattern itself, repeated at every tile the area shows, and is kept as it
//!   is where some tile lies clear of every region: what lies under the region is the same marks
//!   that tile shows. Where every tile meets the region, no tile shows them elsewhere, and a cell
//!   whose own marks meet the region refuses the page as a cell drawn once does;
//! - a cell that shows **text**, an **inline image**, a **shading** or a **form** under the region
//!   refuses the page: the walk is held to the interpreter's placed codes, which a cell's text is
//!   not among, and the rest would need the cell rewritten.

use pdf_render::Transform;
use pdf_render::geom::Point;
use pdf_syntax::lexer::{Lexer, Token};
use pdf_syntax::object::{Name, Object, Stream};

use super::{Entered, MAX_DEPTH, Walk, bbox_of_points, overlaps, stated_matrix};

/// The most tiles of one cell the walk enters for one painted path; past it the cell counts as
/// drawn more than once, which is what it is.
const MAX_TILES: usize = 64;

impl Walk<'_> {
    /// A path or a removed glyph painted in the tiling pattern `/name` meets the region over
    /// `painted`, its box in the display list's space: the cell is entered at each tile the region
    /// meets (see the module comment), or the page is refused by name.
    pub(super) fn enter_tiling_cell(
        &mut self,
        name: &[u8],
        entry: &Object,
        painted: [f32; 4],
    ) -> Result<(), String> {
        let shown = String::from_utf8_lossy(name);
        let refuse = |why: &str| {
            format!(
                "§8.7.3: marks painted in the tiling pattern /{shown} meets the region, and {why}; \
                 the page is refused rather than leave the cell's marks under the cut"
            )
        };
        let object = self.document.resolve(entry);
        let Some(stream) = object.as_stream() else {
            return Err(refuse("the pattern is not a stream"));
        };
        let number = |key: &str| self.document.get_key(&stream.dict, key).as_number();
        let bbox: Vec<f64> = self
            .document
            .get_key(&stream.dict, "BBox")
            .as_array()
            .map_or_default(|items| {
                items
                    .iter()
                    .filter_map(|item| self.document.resolve(item).as_number())
                    .collect()
            });
        let (Some(x_step), Some(y_step), [x0, y0, x1, y1]) =
            (number("XStep"), number("YStep"), bbox.as_slice())
        else {
            return Err(refuse("its /BBox, /XStep or /YStep is not stated"));
        };
        if x_step == 0.0 || y_step == 0.0 {
            return Err(refuse("Table 75 forbids a zero /XStep or /YStep"));
        }
        let to_display = stated_matrix(self.document, &stream.dict).then(self.stream_base);
        let area = match self.graphics.clip {
            Some(clip) => [
                painted[0].max(clip[0]),
                painted[1].max(clip[1]),
                painted[2].min(clip[2]),
                painted[3].min(clip[3]),
            ],
            None => painted,
        };
        let cell = [*x0, *y0, *x1, *y1].map(narrow);
        let Some(tiles) = tiles_meeting(to_display, cell, [x_step, y_step].map(narrow), area)
        else {
            return Err(refuse("its pattern matrix cannot be inverted"));
        };
        let under: Vec<Transform> = tiles
            .iter()
            .copied()
            .filter(|tile| {
                let placed = cell_box(*tile, cell);
                self.regions.iter().any(|region| overlaps(*region, placed))
            })
            .collect();
        if under.is_empty() {
            return Ok(());
        }
        let Some(data) = self.document.decoded_stream_data(stream) else {
            return Err(refuse("its cell did not decode"));
        };
        let drawn = self.cell_refusal(stream, &data);
        if let Some(why) = drawn {
            return Err(refuse(why));
        }
        // A cell's paths are the pattern itself only where some tile clear of every region shows
        // all of them; a cell whose every tile meets the region shows its marks nowhere else
        // (2387-Y16).
        let repeated = (tiles.len() > 1, tiles.len() > under.len());
        match self.walk_cell(entry, stream, &data, (&under, repeated))? {
            Some(why) => Err(refuse(why)),
            None => Ok(()),
        }
    }

    /// Walks the cell at each tile under the region. Returns `Ok(None)` where what the walk asked
    /// for may stand — image clears of a cell drawn once, or nothing at all — and the reason
    /// otherwise.
    fn walk_cell(
        &mut self,
        entry: &Object,
        stream: &Stream,
        data: &[u8],
        (under, (repeated, shown_elsewhere)): (&[Transform], (bool, bool)),
    ) -> Result<Option<&'static str>, String> {
        let pattern_id = entry.as_reference();
        if pattern_id.is_some_and(|id| self.forms_open.contains(&id)) {
            return Ok(Some("its cell paints itself"));
        }
        if self.forms_open.len() >= MAX_DEPTH {
            return Ok(Some(
                "patterns and forms are nested deeper than this removal walks",
            ));
        }
        let resources = self
            .document
            .get_key(&stream.dict, "Resources")
            .as_dict()
            .cloned()
            .unwrap_or_else(|| (*self.page.resources).clone());
        let shared = !pattern_id.is_some_and(|id| self.owns(id));
        let clears_before = self.clears.len();
        let located_before = self.located.len();
        let paths_before = self.paths_cut;
        let mut rewritten = false;
        let entered = Entered::Drawn {
            name_start: 0,
            do_end: 0,
        };
        for tile in under {
            let saved = self.enter_frame(resources.clone(), *tile, entered, false);
            if let Some(id) = pattern_id {
                self.forms_open.push(id);
            }
            if shared {
                self.inside_shared = self.inside_shared.saturating_add(1);
            }
            let walked = self.run_stream(data);
            if shared {
                self.inside_shared = self.inside_shared.saturating_sub(1);
            }
            if pattern_id.is_some() {
                self.forms_open.pop();
            }
            let (edits, states, (named, overrides, masks), _) = self.leave_frame(saved, entered);
            walked?;
            rewritten |= !edits.is_empty()
                || !states.is_empty()
                || !named.is_empty()
                || !overrides.is_empty()
                || !masks.is_empty();
        }
        // The cell's paths are not cut by this walk, and a shading a cell paints is not
        // destroyed in it: what the walk asked of them only says whether they meet the region.
        self.paths_cut = paths_before;
        rewritten |= self.located.len() > located_before;
        self.located.truncate(located_before);
        let cleared = self.clears.len() > clears_before;
        let why = if repeated && cleared {
            Some(
                "its cell draws an image under the region and is drawn in more than one tile, and \
                 one image cannot be destroyed under the region and kept in the tiles outside it",
            )
        } else if repeated {
            (rewritten && !shown_elsewhere).then_some(
                "its cell's own marks meet the region in every tile the painted area shows, so no \
                 tile outside the region shows them, and this removal does not rewrite a cell",
            )
        } else {
            rewritten.then_some(
                "its cell's own marks meet the region, or its image is one something else also \
                 draws, and this removal does not rewrite a cell for one page",
            )
        };
        if why.is_some() {
            self.clears.truncate(clears_before);
        }
        Ok(why)
    }

    /// What the cell's own stream draws that this removal does not edit in a cell: text (`Tj`,
    /// `TJ`, `'`, `"`, §9.4.3), an inline image (`BI`, §8.9.7), a shading (`sh`, §8.7.4.2) or a
    /// form (`Do` on a form `XObject`, §8.10), the first found.
    fn cell_refusal(&self, stream: &Stream, data: &[u8]) -> Option<&'static str> {
        let resources = self.document.get_key(&stream.dict, "Resources");
        let resources = resources
            .as_dict()
            .cloned()
            .unwrap_or_else(|| (*self.page.resources).clone());
        let xobjects = self.document.get_key(&resources, "XObject");
        let mut lexer = Lexer::new(data);
        let mut last_name: Option<Vec<u8>> = None;
        while let Some(token) = lexer.next_token() {
            match token {
                Token::Name(name) => last_name = Some(name),
                Token::Keyword(b"Tj" | b"TJ" | b"'" | b"\"") => {
                    return Some("its cell shows text, which this removal does not edit in a cell");
                }
                Token::Keyword(b"BI") => {
                    return Some(
                        "its cell holds an inline image, which this removal does not edit in a \
                         cell",
                    );
                }
                Token::Keyword(b"sh") => {
                    return Some(
                        "its cell paints a shading, which this removal does not edit in a cell",
                    );
                }
                Token::Keyword(b"Do") => {
                    let target = last_name.as_ref().and_then(|name| {
                        xobjects
                            .as_dict()
                            .and_then(|dict| dict.get_by_name(&Name::new(name.as_slice())))
                            .map(|entry| self.document.resolve(entry))
                    });
                    let image = target
                        .as_ref()
                        .and_then(Object::as_dict)
                        .is_some_and(|dict| {
                            self.document
                                .get_key(dict, "Subtype")
                                .as_name()
                                .is_some_and(|subtype| subtype.as_bytes() == b"Image")
                        });
                    if !image {
                        return Some(
                            "its cell draws a form, which this removal does not edit in a cell",
                        );
                    }
                }
                _ => {}
            }
        }
        None
    }
}

/// The display-space box of the cell's `/BBox` under one tile's placement.
fn cell_box(tile: Transform, cell: [f32; 4]) -> [f32; 4] {
    let corners = [
        (cell[0], cell[1]),
        (cell[2], cell[1]),
        (cell[2], cell[3]),
        (cell[0], cell[3]),
    ]
    .map(|(x, y)| tile.apply(Point::new(x, y)));
    bbox_of_points(
        &corners
            .iter()
            .flat_map(|p| [p.x, p.y])
            .collect::<Vec<f32>>(),
    )
}

/// Every tile placement — the cell translated by a whole number of steps in pattern space, then
/// mapped by `to_display` — whose `/BBox` meets `area`, up to [`MAX_TILES`] and one more, so a
/// caller can tell "more than one" from the count. `None` where the matrix cannot be inverted.
fn tiles_meeting(
    to_display: Transform,
    cell: [f32; 4],
    steps: [f32; 2],
    area: [f32; 4],
) -> Option<Vec<Transform>> {
    let inverse = to_display.invert()?;
    let corners = [
        (area[0], area[1]),
        (area[2], area[1]),
        (area[2], area[3]),
        (area[0], area[3]),
    ]
    .map(|(x, y)| inverse.apply(Point::new(x, y)));
    let reach = bbox_of_points(
        &corners
            .iter()
            .flat_map(|p| [p.x, p.y])
            .collect::<Vec<f32>>(),
    );
    // Tile k covers [cell_lo + k·step, cell_hi + k·step] along an axis; those meeting
    // [reach_lo, reach_hi] are the k between the two quotients, in either order for a negative
    // step.
    let span = |lo: f32, hi: f32, cell_lo: f32, cell_hi: f32, step: f32| -> (i64, i64) {
        let a = (lo - cell_hi) / step;
        let b = (hi - cell_lo) / step;
        (whole(a.min(b).floor()), whole(a.max(b).ceil()))
    };
    let (i0, i1) = span(reach[0], reach[2], cell[0], cell[2], steps[0]);
    let (j0, j1) = span(reach[1], reach[3], cell[1], cell[3], steps[1]);
    // The quotients over-reach by at most one tile at each end, so a span of more indices than
    // the limit holds far more than one tile meeting the area: the grid is not walked whole.
    let limit = i64::try_from(MAX_TILES).unwrap_or(i64::MAX);
    let (i1, j1) = (
        i1.min(i0.saturating_add(limit)),
        j1.min(j0.saturating_add(limit)),
    );
    let mut tiles = Vec::new();
    for i in i0..=i1 {
        for j in j0..=j1 {
            let tile =
                Transform::translate(as_step(i) * steps[0], as_step(j) * steps[1]).then(to_display);
            if overlaps(cell_box(tile, cell), area) {
                tiles.push(tile);
                if tiles.len() > MAX_TILES {
                    return Some(tiles);
                }
            }
        }
    }
    Some(tiles)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a pattern's /BBox and /Matrix are page numbers, inside f32"
)]
fn narrow(value: f64) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a tile index is clamped to a range far inside i64 before the cast"
)]
fn whole(value: f32) -> i64 {
    value.clamp(-1.0e6, 1.0e6) as i64
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a tile index is at most a million in magnitude, exact in f32's range of integers \
              to sixteen million"
)]
fn as_step(index: i64) -> f32 {
    index as f32
}
