//! XFA 3.3's layout processor, its positioned half: the merged Form DOM placed on pages as a tree
//! of nodes with absolute positions, which a host converts into what it draws (A1607, ADR 4278).
//!
//! Page 264 says the whole of positioned layout in one sentence: each content area lies at an
//! absolute position on a page, each subform relative to a content area and each object relative
//! to its subform, so an object's place on the page is its offsets summed up the tree. Page 288
//! gives the order: the layout starts at the first `contentArea` of the first `pageSet` of the
//! root subform, places the `pageArea`'s own content first as the page's background, then the
//! content area, and in it the root subform and what it holds, in document order.
//!
//! What this module places, each rule with its page:
//!
//! - **an offset from the parent's nominal content region** — `x` to the right and `y` down from
//!   its top-left corner, after the parent's margins (pages 266 and 662), zero where absent;
//! - **the anchor** — the point of the object's nominal extent the offset places, one of nine
//!   (pages 267 and 728), so that growth goes away from it (pages 277–279);
//! - **the margins** — the nominal content region is the nominal extent less the `margin`
//!   element's insets (page 50); an `area` has none (page 264);
//! - **fixed and growable sizes** — `w` and `h` fix an axis and the minimum and maximum then do
//!   not apply; where one is absent the axis grows to its content between the two, a maximum below
//!   the minimum swapped with a warning (pages 275–277);
//! - **what an object's size grows to** — a positioned container's content is the box its
//!   members' nominal extents fill (pages 264 and 277); a `draw`'s text, or a field's value, is
//!   its lines, as wide as the longest and as tall as their line heights together (pages 52 and
//!   278), measured by the host; a `draw` of a geometric figure or an image takes its minimum where
//!   it states no size (page 276);
//! - **presence** — `hidden` and `inactive` take no part in layout, and `invisible` takes space and
//!   is not drawn (pages 731–732).
//!
//! **What it does not place yet is said, never guessed.** A container whose `layout` flows its
//! content (page 279), and so a dynamic form's root subform, has its members declined by name; so
//! is a line of text wider than a container that does not grow to hold it, which page 56's line
//! breaking is for. Pagination — breaks, overflow, `pagePosition`, later pages — and the drawing of
//! borders, fills, captions and widgets are later slices (`doc/todo/78` section 4).
//!
//! **Text is the host's** (A1607): [`TextMetrics`] measures a run in a [`Font`] the template
//! names, and the tree carries each line as a [`TextRun`] in that font. No font program is read
//! here and none is looked up on the system.
//!
//! Every length is in points from the page's top-left corner, the `pageArea`'s origin (page 267),
//! x to the right and y down.

use std::collections::BTreeMap;

use crate::merge::{FormDom, FormNode};
use crate::template::{
    BoxModel, Class, Container, Draw, Fixed, Font, Member, Presence, Strategy, Template,
};

/// The most layout nodes one layout makes.
///
/// XFA 3.3 states no limit, so this is a resource bound rather than a reading (principle 3): a
/// repeated subform's `draw`s are placed once for each instance, so a form within the merge's own
/// bound ([`crate::merge::MAX_FORM_NODES`]) can still ask for its node count times its `draw`s.
/// Four times the merge's bound is far past every sampled form's page one.
pub const MAX_LAYOUT_NODES: usize = 1 << 20;

/// A text measurement the host supplies, in the font the template names (A1607).
///
/// The layout needs two facts of a font and nothing else: how far a run of text advances, and how
/// far a line reaches above and below its baseline. Which face stands for a typeface, and where
/// its program comes from, is the host's to decide; the [`TextRun`]s it is handed back name the
/// same [`Font`], so that the face it measured with is the face it draws with.
pub trait TextMetrics {
    /// How far `text`, one line of it, advances when set in `font`, in points.
    fn advance(&self, font: &Font, text: &str) -> f64;
    /// How far a line set in `font` reaches above and below its baseline, in points.
    fn line(&self, font: &Font) -> LineMetrics;
}

/// A font's vertical reach, in points, each measured away from the baseline and not negative.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LineMetrics {
    /// The height above the baseline.
    pub ascent: f64,
    /// The depth below the baseline.
    pub descent: f64,
}

impl LineMetrics {
    /// One line's height: page 52 sums the lines' heights, each the reach of its characters
    /// above and below the baseline.
    #[must_use]
    pub fn height(self) -> f64 {
        self.ascent + self.descent
    }
}

/// Why a layout stopped.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    /// The layout would make more than [`MAX_LAYOUT_NODES`] nodes.
    #[error("the layout would make more than {MAX_LAYOUT_NODES} nodes")]
    TooLarge,
}

/// A rectangle on the page, in points: its top-left corner, its width and its height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    /// The left edge.
    pub x: f64,
    /// The top edge.
    pub y: f64,
    /// The width.
    pub w: f64,
    /// The height.
    pub h: f64,
}

impl Rect {
    /// The right edge.
    #[must_use]
    pub fn right(self) -> f64 {
        self.x + self.w
    }

    /// The bottom edge.
    #[must_use]
    pub fn bottom(self) -> f64 {
        self.y + self.h
    }
}

/// What a layout node is a copy of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The page's `pageArea`, by its template index.
    PageArea(usize),
    /// A `contentArea`, by its index in [`Template::content_area`]'s list.
    ContentArea(usize),
    /// A container of the Form DOM: its template index and its Form DOM node.
    Container {
        /// The template container.
        template: usize,
        /// The Form DOM node, which carries its data.
        form: usize,
    },
    /// A `draw`, by its index in [`Template::draw`]'s list.
    Draw(usize),
}

/// One line of text placed on the page.
#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
    /// The line's characters.
    pub text: String,
    /// The font the template names for it, which the host measured it in.
    pub font: Font,
    /// Where the line starts.
    pub x: f64,
    /// Where its baseline lies.
    pub baseline: f64,
    /// How far it advances, as the host measured it.
    pub advance: f64,
}

/// One node of the layout: an object placed on a page.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// What it is a copy of.
    pub source: Source,
    /// The node it lies in; `None` for the page area.
    pub parent: Option<usize>,
    /// Its nominal extent (page 49).
    pub extent: Rect,
    /// Its nominal content region: the extent less its margins (page 50).
    pub content: Rect,
    /// Whether it is drawn: an `invisible` object takes space and is not (page 732).
    pub visible: bool,
    /// Its text, a line a run, in reading order.
    pub text: Vec<TextRun>,
}

/// One page: its nodes in the order page 288 adds them to the Layout DOM, which is the order they
/// are drawn in — the `pageArea` first, its background, then the content area and its content.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    /// The nodes; a node's parent comes before it.
    pub nodes: Vec<Node>,
}

/// An object the layout reached and said something of: what it is, and what was said, with its
/// page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remark {
    /// The object's name, or its class where it has none.
    pub object: String,
    /// What was said.
    pub what: &'static str,
}

/// A form laid out: its pages, and what the layout declined or warned of.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    /// The pages, in order.
    pub pages: Vec<Page>,
    /// The constructions reached that this layout does not place yet, each by name.
    pub declined: Vec<Remark>,
    /// The warnings XFA 3.3 asks a layout processor to emit (page 277).
    pub warned: Vec<Remark>,
}

/// Lays out the Form DOM `form`, merged from `template`, measuring text with `metrics`.
///
/// # Errors
///
/// [`LayoutError::TooLarge`]: the layout would pass [`MAX_LAYOUT_NODES`].
pub fn lay_out(
    template: &Template,
    form: &FormDom,
    metrics: &dyn TextMetrics,
) -> Result<Layout, LayoutError> {
    lay_out_within(template, form, metrics, MAX_LAYOUT_NODES)
}

/// [`lay_out`] under a node budget of `budget`, so that a test can reach the bound.
fn lay_out_within(
    template: &Template,
    form: &FormDom,
    metrics: &dyn TextMetrics,
    budget: usize,
) -> Result<Layout, LayoutError> {
    lay_out_counting(template, form, metrics, budget).map(|(layout, _)| layout)
}

/// [`lay_out_within`], answering as well how many nodes the layout looked at to find what it
/// places, so that a test can hold the work to the page's size (2489-Z01).
fn lay_out_counting(
    template: &Template,
    form: &FormDom,
    metrics: &dyn TextMetrics,
    budget: usize,
) -> Result<(Layout, usize), LayoutError> {
    let mut run = Run {
        template,
        form: form.nodes(),
        metrics,
        budget,
        placed: 0,
        nodes: Vec::new(),
        reach: Vec::new(),
        layout: Layout::default(),
        looked_at: 0,
    };
    run.first_page()?;
    Ok((run.layout, run.looked_at))
}

/// What one object brings to its parent's layout: its box model, its font, its presence and
/// whether it is a geometric figure or an image, which does not grow (page 276).
struct Object<'a> {
    source: Source,
    name: String,
    box_model: &'a BoxModel,
    font: &'a Font,
    presence: Presence,
    text: Option<&'a str>,
    grows: bool,
    /// Whether its margins apply: an `area` has none (page 264).
    margined: bool,
}

/// One layout in progress: the page being built and what has been said.
struct Run<'a> {
    template: &'a Template,
    form: &'a [FormNode],
    metrics: &'a dyn TextMetrics,
    budget: usize,
    /// How many nodes every page so far holds, the one being built included.
    placed: usize,
    nodes: Vec<Node>,
    /// Beside each node of `nodes`, the right and bottom edges its members' extents reach so far,
    /// in its content region: a member adds its extent as it closes, so a node's content is known
    /// when it closes without a look at any other node (2489-Z01).
    reach: Vec<(f64, f64)>,
    layout: Layout,
    /// How many Form DOM nodes were looked at to find a node's members, which a test holds to the
    /// page's size.
    looked_at: usize,
}

impl Run<'_> {
    /// Page 288's start: the first `contentArea` of the first `pageArea` of the first `pageSet`
    /// that is a child of the root subform, the page area's background before it.
    fn first_page(&mut self) -> Result<(), LayoutError> {
        let Some(root) = self.form.iter().position(|node| node.parent.is_none()) else {
            return Ok(());
        };
        let page_area = self
            .form_children(root)
            .find(|&child| self.class_of(child) == Some(Class::PageSet))
            .and_then(|set| {
                self.form_children(set)
                    .find(|&child| self.class_of(child) == Some(Class::PageArea))
            });
        let Some(page_area) = page_area else {
            self.decline(
                root,
                "holds no pageSet with a pageArea, where page 288 starts the layout",
            );
            return Ok(());
        };
        let Some(area_template) = self.form.get(page_area).map(|node| node.template) else {
            return Ok(());
        };
        // Pages 780–781: the page is the size of the page area's `medium`. A medium that states
        // no size names its stock only as a key into an XDC file, which no resource carries, so
        // the page keeps no size and says so rather than taking one from a file it does not hold.
        let medium = self
            .template
            .get(area_template)
            .and_then(|area| area.medium);
        if medium.is_none() {
            self.decline(
                page_area,
                "states no medium size; page 781 keys its stock to an XDC file",
            );
        }
        let sheet = medium.map_or_default(|medium| Rect {
            x: 0.0,
            y: 0.0,
            w: medium.width,
            h: medium.height,
        });
        let page = self.push(Node {
            source: Source::PageArea(area_template),
            parent: None,
            extent: sheet,
            content: sheet,
            visible: true,
            text: Vec::new(),
        })?;
        // Page 288: the page area's own content is the page's background, placed ahead of every
        // other content of the page; its content areas are where the foreground goes.
        self.lay_members(page_area, page)?;
        let first_area = self.template.get(area_template).and_then(|area| {
            area.members.iter().find_map(|member| match member {
                Member::ContentArea(index) => Some(*index),
                _ => None,
            })
        });
        let Some(first_area) = first_area else {
            self.decline(
                page_area,
                "holds no contentArea, where page 288 places content",
            );
            self.finish_page();
            return Ok(());
        };
        let content_area = self
            .template
            .content_area(first_area)
            .map_or_default(|area| area.box_model.clone());
        // not a repair: `ContentArea::read` has put page 265's inferred size in every absent one,
        //   so these defaults are never taken.
        let (w, h) = (
            content_area.w.unwrap_or_default(),
            content_area.h.unwrap_or_default(),
        );
        let extent = Rect {
            x: content_area.x,
            y: content_area.y,
            w,
            h,
        };
        let area = self.push(Node {
            source: Source::ContentArea(first_area),
            parent: Some(page),
            extent,
            content: extent,
            visible: true,
            text: Vec::new(),
        })?;
        self.lay_container(root, area)?;
        self.finish_page();
        Ok(())
    }

    /// Lays out the members of the Form DOM node `form` — its containers' instances and its
    /// template container's `draw`s, in document order — inside the layout node `parent`.
    fn lay_members(&mut self, form: usize, parent: usize) -> Result<(), LayoutError> {
        let template = self.template;
        let Some(container) = self
            .form
            .get(form)
            .and_then(|node| template.get(node.template))
        else {
            return Ok(());
        };
        // The Form DOM children grouped by their template container, each group in document order,
        // so that each template member finds its instances without a look at every child.
        let mut instances: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for child in self.form_children(form) {
            if let Some(node) = self.form.get(child) {
                instances.entry(node.template).or_default().push(child);
            }
        }
        self.looked_at = self
            .looked_at
            .saturating_add(instances.values().map(Vec::len).sum());
        for member in &container.members {
            match *member {
                Member::Container(child) => {
                    for &instance in instances.get(&child).map_or_default(Vec::as_slice) {
                        self.lay_container(instance, parent)?;
                    }
                }
                Member::Draw(index) => {
                    if let Some(draw) = self.template.draw(index) {
                        self.lay_draw(index, draw, parent)?;
                    }
                }
                // A page area's content areas are placed by `first_page`, not as background.
                Member::ContentArea(_) => {}
            }
        }
        Ok(())
    }

    /// Lays out the Form DOM node `form`, a container, inside the layout node `parent`.
    fn lay_container(&mut self, form: usize, parent: usize) -> Result<(), LayoutError> {
        let template = self.template;
        let Some(node) = self.form.get(form) else {
            return Ok(());
        };
        let Some(container) = template.get(node.template) else {
            return Ok(());
        };
        match container.class {
            // Page 264: a page set and its page areas are pages, not content; `first_page`
            // reads them.
            Class::PageSet | Class::PageArea => return Ok(()),
            // Page 851 gives a subform set no `x`, `y`, `w`, `h` or `margin`, so it has no box of its
            // own: its instances lie in its parent's.
            Class::SubformSet => return self.lay_members(form, parent),
            Class::Subform | Class::Field | Class::ExclGroup | Class::Area => {}
        }
        let text = (container.class == Class::Field)
            .then_some(node.value.as_deref())
            .flatten();
        let object = Object {
            source: Source::Container {
                template: node.template,
                form,
            },
            name: label(container),
            box_model: &container.box_model,
            font: &container.font,
            presence: node.presence,
            text,
            grows: true,
            margined: container.class != Class::Area,
        };
        let Some(at) = self.open(&object, parent)? else {
            return Ok(());
        };
        // Page 268: an area always lays out positioned; an exclusion group takes its parent's
        // strategy, and its parent is positioned, or this container would not be being placed.
        let strategy = match container.class {
            Class::Area | Class::ExclGroup => &Strategy::Positioned,
            _ => &container.box_model.strategy,
        };
        match strategy {
            Strategy::Positioned => self.lay_members(form, at)?,
            Strategy::Flowed(_) => self.decline(
                form,
                "lays its content out flowed (page 279), which this layout does not place yet",
            ),
        }
        self.close(&object, at);
        Ok(())
    }

    /// Lays out the `draw` at `index` inside the layout node `parent`.
    fn lay_draw(&mut self, index: usize, draw: &Draw, parent: usize) -> Result<(), LayoutError> {
        let (text, grows) = match &draw.content {
            Fixed::Text(text) => (Some(text.as_str()), true),
            Fixed::Empty => (None, true),
            // Page 276: a figure or an image does not grow; its minimum stands for an absent
            // size.
            Fixed::Other(_) => (None, false),
        };
        let object = Object {
            source: Source::Draw(index),
            // not a repair: a remark's label for a nameless draw is its class; no value is read.
            name: draw.name.clone().unwrap_or_else(|| "draw".to_owned()),
            box_model: &draw.box_model,
            font: &draw.font,
            presence: draw.presence,
            text,
            grows,
            margined: true,
        };
        if let Some(at) = self.open(&object, parent)? {
            self.close(&object, at);
        }
        Ok(())
    }

    /// Adds `object`'s node under `parent`, its size and position not yet known; `None` where its
    /// presence keeps it out of layout (page 732).
    fn open(&mut self, object: &Object<'_>, parent: usize) -> Result<Option<usize>, LayoutError> {
        if matches!(object.presence, Presence::Hidden | Presence::Inactive) {
            return Ok(None);
        }
        self.push(Node {
            source: object.source,
            parent: Some(parent),
            extent: Rect::default(),
            content: Rect::default(),
            visible: object.presence == Presence::Visible,
            text: Vec::new(),
        })
        .map(Some)
    }

    /// Sizes and places the node `at` of `object` once its members are laid out: its content's
    /// natural size, its fixed or growable extent, its anchor, its margins and its text, every
    /// rectangle relative to its parent's nominal content region until `finish_page`.
    fn close(&mut self, object: &Object<'_>, at: usize) {
        let box_model = object.box_model;
        let margin = if object.margined {
            box_model.margin
        } else {
            crate::template::Margin::default()
        };
        // The text's lines (page 278: a newline starts the next line), measured by the host.
        let lines: Vec<(&str, f64)> =
            object
                .text
                .filter(|text| !text.is_empty())
                .map_or_default(|text| {
                    text.split(['\n', '\u{2029}'])
                        .map(|line| line.trim_end_matches('\r'))
                        .map(|line| (line, self.metrics.advance(object.font, line)))
                        .collect()
                });
        // The host is asked for a font only where text is set in it: a face is a load, and a
        // container that holds no text has none to measure (ADR 4294).
        let metrics = if lines.is_empty() {
            LineMetrics::default()
        } else {
            self.metrics.line(object.font)
        };
        let text_w = lines.iter().map(|&(_, w)| w).fold(0.0, f64::max);
        let text_h = lines.iter().map(|_| metrics.height()).sum::<f64>();
        // Pages 264 and 277: a positioned container's content is what its members' nominal
        // extents fill, from its content region's top-left corner.
        // not a repair: `push` gave the node `at` its reach as it opened it, so the default is
        //   never taken.
        let (members_w, members_h) = self.reach.get(at).copied().unwrap_or_default();
        let natural_w = text_w.max(members_w) + margin.left + margin.right;
        let natural_h = text_h.max(members_h) + margin.top + margin.bottom;
        let w = self.axis(
            object,
            box_model.w,
            (box_model.min_w, box_model.max_w),
            natural_w,
        );
        let h = self.axis(
            object,
            box_model.h,
            (box_model.min_h, box_model.max_h),
            natural_h,
        );
        // Pages 267 and 277: the offset places the anchor, so the extent lies back from it by
        // the anchor's share of each size, and growth goes away from it.
        let (across, down) = box_model.anchor.fractions();
        let extent = Rect {
            x: box_model.x - across * w,
            y: box_model.y - down * h,
            w,
            h,
        };
        let content = Rect {
            x: extent.x + margin.left,
            y: extent.y + margin.top,
            w: (w - margin.left - margin.right).max(0.0),
            h: (h - margin.top - margin.bottom).max(0.0),
        };
        if lines.iter().any(|&(_, advance)| advance > content.w)
            && (box_model.w.is_some() || box_model.max_w.is_some())
        {
            self.layout.declined.push(Remark {
                object: object.name.clone(),
                what: "holds a line wider than it may grow, which page 56's line breaking would \
                       break and this layout does not yet",
            });
        }
        let mut baseline = content.y;
        let text = lines
            .into_iter()
            .map(|(line, advance)| {
                baseline += metrics.ascent;
                let run = TextRun {
                    text: line.to_owned(),
                    font: object.font.clone(),
                    x: content.x,
                    baseline,
                    advance,
                };
                baseline += metrics.descent;
                run
            })
            .collect();
        // Members were placed relative to this node's content region; they move with it in
        // `finish_page`, which adds each parent's content origin to its children.
        let parent = self.nodes.get_mut(at).and_then(|node| {
            node.extent = extent;
            node.content = content;
            node.text = text;
            node.parent
        });
        if let Some((right, bottom)) = parent.and_then(|parent| self.reach.get_mut(parent)) {
            *right = right.max(extent.right());
            *bottom = bottom.max(extent.bottom());
        }
    }

    /// One axis's size (pages 275–277): the fixed size where one is stated; otherwise the natural
    /// size held between the minimum and the maximum, a maximum below the minimum swapped with a
    /// warning; and for an object that does not grow, its minimum.
    fn axis(
        &mut self,
        object: &Object<'_>,
        fixed: Option<f64>,
        (min, max): (f64, Option<f64>),
        natural: f64,
    ) -> f64 {
        if let Some(fixed) = fixed {
            return fixed;
        }
        if !object.grows {
            return min;
        }
        let (min, max) = match max {
            Some(max) if max < min => {
                self.layout.warned.push(Remark {
                    object: object.name.clone(),
                    what: "states a maximum below its minimum, which page 277 swaps with a warning",
                });
                (max, Some(min))
            }
            _ => (min, max),
        };
        let size = natural.max(min);
        max.map_or(size, |max| size.min(max))
    }

    /// Ends the page: every node's rectangles and text moved from its parent's content region
    /// to the page, parents first, and the page added to the layout.
    fn finish_page(&mut self) {
        let mut nodes = std::mem::take(&mut self.nodes);
        self.reach.clear();
        for at in 0..nodes.len() {
            let Some(origin) = nodes[at]
                .parent
                .and_then(|parent| nodes.get(parent))
                .map(|parent| (parent.content.x, parent.content.y))
            else {
                continue;
            };
            let node = &mut nodes[at];
            node.extent.x += origin.0;
            node.extent.y += origin.1;
            node.content.x += origin.0;
            node.content.y += origin.1;
            for run in &mut node.text {
                run.x += origin.0;
                run.baseline += origin.1;
            }
        }
        self.layout.pages.push(Page { nodes });
    }

    /// Adds `node` to the page being built, within the budget.
    fn push(&mut self, node: Node) -> Result<usize, LayoutError> {
        if self.placed >= self.budget {
            return Err(LayoutError::TooLarge);
        }
        // Below the budget, so it cannot overflow.
        self.placed = self.placed.saturating_add(1);
        let at = self.nodes.len();
        self.nodes.push(node);
        self.reach.push((0.0, 0.0));
        Ok(at)
    }

    /// The Form DOM children of `form`, in order.
    fn form_children(&self, form: usize) -> impl Iterator<Item = usize> + '_ {
        self.form
            .get(form)
            .map_or_default(|node| node.children.as_slice())
            .iter()
            .copied()
    }

    /// The template class of the Form DOM node `form`.
    fn class_of(&self, form: usize) -> Option<Class> {
        let node = self.form.get(form)?;
        self.template.get(node.template).map(|c| c.class)
    }

    /// Declines the Form DOM node `form`'s construction `what`.
    fn decline(&mut self, form: usize, what: &'static str) {
        let object = self
            .form
            .get(form)
            .and_then(|node| self.template.get(node.template))
            .map_or_else(|| "?".to_owned(), label);
        self.layout.declined.push(Remark { object, what });
    }
}

/// A container's name, or its class where it has none (page 96's `#class`).
fn label(container: &Container) -> String {
    // not a repair: a remark's label for a nameless container is its class, as page 96's `#class`
    //   names it; no value is read.
    container
        .name
        .clone()
        .unwrap_or_else(|| container.class.name().to_owned())
}

#[cfg(test)]
mod tests;
