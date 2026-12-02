//! What the template says about where its objects go: each container's box model, its font, and
//! the objects the layout places that are not containers of the merge — the `draw`s and the
//! `contentArea`s — read so that the layout processor ([`crate::layout`]) can run without the
//! packet's tree, which the template's reading drops (ADR 4107).
//!
//! Every length is held in points, one seventy-second of an inch (XFA 3.3 page 37), from the top
//! left, x to the right and y down (page 266). What is read, with its page:
//!
//! - a measurement: an optional sign, a number and an optional unit of `in`, `cm`, `mm` or `pt`,
//!   inches where none is written (pages 36–37);
//! - `x` and `y`, zero where absent (page 266), and `anchorType`, the point of the nominal extent
//!   they place, top left where absent (pages 267 and 728);
//! - `w` and `h`, which fix a size, and `minW`, `maxW`, `minH` and `maxH`, which bound a growable
//!   one: an absent or empty `w` or `h` leaves the axis growable (page 730), a `max` of zero is no
//!   limit (pages 277 and 731), and `-1` for any of them is undefined (page 276), so it and any
//!   other negative size is read as absent and noted;
//! - the `margin` element's four insets, zero where absent (page 776), which make the nominal
//!   content region (page 50);
//! - a subform's `layout`, `position` where absent (page 268);
//! - the `font` element's `typeface`, `size`, `weight` and `posture`, Courier at ten points where
//!   absent (page 743).

use crate::xml::{Element, Tree};

use super::{Noted, Presence, note};

/// Points in an inch (XFA 3.3 page 37: a point is exactly 1/72 inch).
const POINTS_PER_INCH: f64 = 72.0;
/// Points in a centimetre (page 37: an inch is exactly 2.54 centimetres).
const POINTS_PER_CM: f64 = POINTS_PER_INCH / 2.54;

/// The point of an object's nominal extent that its `x` and `y` place (pages 267 and 728).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Anchor {
    /// `topLeft`, the default.
    #[default]
    TopLeft,
    /// `topCenter`: the middle of the top edge.
    TopCenter,
    /// `topRight`.
    TopRight,
    /// `middleLeft`: the middle of the left edge.
    MiddleLeft,
    /// `middleCenter`: the centre.
    MiddleCenter,
    /// `middleRight`: the middle of the right edge.
    MiddleRight,
    /// `bottomLeft`.
    BottomLeft,
    /// `bottomCenter`: the middle of the bottom edge.
    BottomCenter,
    /// `bottomRight`.
    BottomRight,
}

impl Anchor {
    /// Reads `anchorType`; a value page 728 does not list is the default, and noted.
    fn of(value: Option<&str>, noted: &mut Vec<Noted>) -> Self {
        let Some(value) = value.map(str::trim).filter(|value| !value.is_empty()) else {
            return Self::TopLeft;
        };
        match value {
            "topLeft" => Self::TopLeft,
            "topCenter" => Self::TopCenter,
            "topRight" => Self::TopRight,
            "middleLeft" => Self::MiddleLeft,
            "middleCenter" => Self::MiddleCenter,
            "middleRight" => Self::MiddleRight,
            "bottomLeft" => Self::BottomLeft,
            "bottomCenter" => Self::BottomCenter,
            "bottomRight" => Self::BottomRight,
            _ => {
                note(noted, Noted::AttributeUnusable);
                Self::TopLeft
            }
        }
    }

    /// How far the anchor lies across the extent from its left edge and down from its top, each
    /// as a fraction of the width and of the height.
    #[must_use]
    pub fn fractions(self) -> (f64, f64) {
        let across = match self {
            Self::TopLeft | Self::MiddleLeft | Self::BottomLeft => 0.0,
            Self::TopCenter | Self::MiddleCenter | Self::BottomCenter => 0.5,
            Self::TopRight | Self::MiddleRight | Self::BottomRight => 1.0,
        };
        let down = match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => 0.0,
            Self::MiddleLeft | Self::MiddleCenter | Self::MiddleRight => 0.5,
            Self::BottomLeft | Self::BottomCenter | Self::BottomRight => 1.0,
        };
        (across, down)
    }
}

/// The insets of a `margin` element (page 776), in points.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Margin {
    /// `topInset`.
    pub top: f64,
    /// `leftInset`.
    pub left: f64,
    /// `bottomInset`.
    pub bottom: f64,
    /// `rightInset`.
    pub right: f64,
}

/// How a container lays out what it holds: a subform's `layout` (page 268).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Strategy {
    /// `position`, the default: each object placed by its own `x`, `y` and anchor.
    #[default]
    Positioned,
    /// A flowing strategy — `tb`, `lr-tb`, `rl-tb`, `table`, `row` or `rl-row` — by its value.
    Flowed(String),
}

/// A container's box model as the template states it (pages 49–51 and 264–268), in points.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoxModel {
    /// `x`: the anchor's distance right of the parent's nominal content region's left edge.
    pub x: f64,
    /// `y`: the anchor's distance below the parent's nominal content region's top edge.
    pub y: f64,
    /// `w`, where it fixes the width.
    pub w: Option<f64>,
    /// `h`, where it fixes the height.
    pub h: Option<f64>,
    /// `minW`, zero where absent.
    pub min_w: f64,
    /// `maxW`, where it limits the width; zero and absence are no limit.
    pub max_w: Option<f64>,
    /// `minH`, zero where absent.
    pub min_h: f64,
    /// `maxH`, where it limits the height.
    pub max_h: Option<f64>,
    /// `anchorType`.
    pub anchor: Anchor,
    /// The `margin` element's insets.
    pub margin: Margin,
    /// The `layout` attribute.
    pub strategy: Strategy,
}

impl BoxModel {
    /// Reads the box model of the element at `at`.
    pub(crate) fn read(tree: &Tree, at: usize, element: &Element, noted: &mut Vec<Noted>) -> Self {
        // `sized` is false for `x` and `y`, which page 268 lets be negative (a forbidden condition
        // with an unspecified result, read as written), and true for the sizes, which no negative
        // value means anything for: page 276 makes -1 undefined, and a smaller one is no length.
        let mut length = |name: &str, sized: bool| -> Option<f64> {
            let value = element.attribute(name)?.trim();
            if value.is_empty() {
                // not a repair: page 730 reads an empty `w` or `h` as an absent one.
                return None;
            }
            let read = measurement(value).filter(|&points| !sized || points >= 0.0);
            if read.is_none() {
                note(noted, Noted::AttributeUnusable);
            }
            read
        };
        // not a repair: pages 266 and 733 give an absent `x` or `y` the value zero, page 731 an
        //   absent minimum zero; an unusable value is noted in `length`.
        let x = length("x", false).unwrap_or_default();
        let y = length("y", false).unwrap_or_default();
        let w = length("w", true);
        let h = length("h", true);
        // not a repair: as above, an absent minimum is zero (page 731).
        let min_w = length("minW", true).unwrap_or_default();
        // Pages 277 and 731: a maximum of zero states no limit, like an absent one.
        let max_w = length("maxW", true).filter(|&max| max != 0.0);
        // not a repair: as above.
        let min_h = length("minH", true).unwrap_or_default();
        let max_h = length("maxH", true).filter(|&max| max != 0.0);
        let anchor = Anchor::of(element.attribute("anchorType"), noted);
        let margin = tree
            .child(at, "margin")
            .and_then(|margin| tree.get(margin))
            .map_or_default(|margin| {
                let mut inset = |name: &str| {
                    let value = margin.attribute(name)?.trim();
                    let read = measurement(value);
                    if read.is_none() {
                        note(noted, Noted::AttributeUnusable);
                    }
                    read
                };
                // not a repair: page 776 gives each absent inset `0in`; an unusable one is noted
                //   in `inset`.
                Margin {
                    top: inset("topInset").unwrap_or_default(),
                    left: inset("leftInset").unwrap_or_default(),
                    bottom: inset("bottomInset").unwrap_or_default(),
                    right: inset("rightInset").unwrap_or_default(),
                }
            });
        let strategy = match element.attribute("layout").map(str::trim) {
            None | Some("" | "position") => Strategy::Positioned,
            Some(flowed) => Strategy::Flowed(flowed.to_owned()),
        };
        Self {
            x,
            y,
            w,
            h,
            min_w,
            max_w,
            min_h,
            max_h,
            anchor,
            margin,
            strategy,
        }
    }
}

/// The font a `draw` or a `field` sets its text in (page 741), as the template names it: which
/// face that is, and its metrics, are the host's (A1607).
#[derive(Debug, Clone, PartialEq)]
pub struct Font {
    /// `typeface`: Courier where absent (page 743).
    pub typeface: String,
    /// `size` in points: ten where absent (page 743).
    pub size: f64,
    /// Whether `weight` is `bold`.
    pub bold: bool,
    /// Whether `posture` is `italic`.
    pub italic: bool,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            typeface: "Courier".to_owned(),
            size: 10.0,
            bold: false,
            italic: false,
        }
    }
}

impl Font {
    /// Reads the `font` element under `at`, or the defaults where it has none.
    pub(crate) fn read(tree: &Tree, at: usize, noted: &mut Vec<Noted>) -> Self {
        let Some(font) = tree.child(at, "font").and_then(|font| tree.get(font)) else {
            return Self::default();
        };
        let default = Self::default();
        let size = match font.attribute("size").map(str::trim) {
            None | Some("") => default.size,
            Some(size) => measurement(size)
                .filter(|&size| size > 0.0)
                .unwrap_or_else(|| {
                    note(noted, Noted::AttributeUnusable);
                    default.size
                }),
        };
        Self {
            typeface: font
                .attribute("typeface")
                .map(str::trim)
                .filter(|typeface| !typeface.is_empty())
                .map_or(default.typeface, str::to_owned),
            size,
            bold: font.attribute("weight").map(str::trim) == Some("bold"),
            italic: font.attribute("posture").map(str::trim) == Some("italic"),
        }
    }
}

/// What a `draw`'s `value` holds (page 29's fixed content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fixed {
    /// No `value`, or one holding nothing.
    Empty,
    /// A `text` element's content.
    Text(String),
    /// Another content element — `line`, `rectangle`, `arc`, `image`, `exData` and the rest — by
    /// its name, which the layout places and does not yet draw.
    Other(String),
}

/// A `draw`: an object of fixed content, placed by the layout and bound to no data.
#[derive(Debug, Clone, PartialEq)]
pub struct Draw {
    /// Its `name`, where it states one.
    pub name: Option<String>,
    /// Its box model.
    pub box_model: BoxModel,
    /// Its font.
    pub font: Font,
    /// Its `presence`.
    pub presence: Presence,
    /// Its `value`'s content.
    pub content: Fixed,
}

impl Draw {
    /// Reads the `draw` element at `at`.
    pub(crate) fn read(tree: &Tree, at: usize, element: &Element, noted: &mut Vec<Noted>) -> Self {
        let content = tree
            .child(at, "value")
            .and_then(|value| tree.get(value))
            .and_then(|value| value.children.iter().find_map(|&child| tree.get(child)))
            .map_or(Fixed::Empty, |content| match content.local.as_str() {
                "text" => Fixed::Text(content.text.clone()),
                other => Fixed::Other(other.to_owned()),
            });
        Self {
            name: element
                .attribute("name")
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
            box_model: BoxModel::read(tree, at, element, noted),
            font: Font::read(tree, at, noted),
            presence: Presence::of(element.attribute("presence")),
            content,
        }
    }
}

/// A `contentArea`: a region of a page area that receives content (pages 264 and 661).
#[derive(Debug, Clone, PartialEq)]
pub struct ContentArea {
    /// Its `name`, where it states one.
    pub name: Option<String>,
    /// Its position and size; `w` and `h` are mandatory (page 264), and where one is absent its
    /// minimum stands in for it, then zero, the inference page 265 allows.
    pub box_model: BoxModel,
}

impl ContentArea {
    /// Reads the `contentArea` element at `at`.
    pub(crate) fn read(tree: &Tree, at: usize, element: &Element, noted: &mut Vec<Noted>) -> Self {
        let mut box_model = BoxModel::read(tree, at, element, noted);
        // Page 265: an absent mandatory size is inferred from context or taken as zero, so that
        // processing continues; the minimum is the context the element itself states.
        // not a repair: page 265 lets an absent size be inferred from context or taken as zero.
        box_model.w = Some(box_model.w.unwrap_or(box_model.min_w));
        box_model.h = Some(box_model.h.unwrap_or(box_model.min_h));
        Self {
            name: element
                .attribute("name")
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
            box_model,
        }
    }
}

/// One object a container holds, in document order, which is the order the layout places them
/// in and the appearance order of page 70.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Member {
    /// A container, by its index in the template.
    Container(usize),
    /// A `draw`, by its index in [`super::Template::draw`]'s list.
    Draw(usize),
    /// A `contentArea`, by its index in [`super::Template::content_area`]'s list.
    ContentArea(usize),
}

/// A measurement (pages 36–37) in points: an optional sign, a number with optional fractional
/// digits, and an optional unit of `in`, `cm`, `mm` or `pt`, inches where none is written. The
/// relative units `em` and `%` are refused, since page 37 allows them only where an element says
/// so and no length this module reads does.
#[must_use]
pub fn measurement(text: &str) -> Option<f64> {
    let text = text.trim();
    // not a repair: the three defaults below split the text where page 36's grammar splits it —
    //   a number with no unit runs to the end, and an unsigned one has no sign to strip — and a
    //   number that does not parse is refused (`None`), which the caller notes.
    let split = text
        .find(|c: char| c.is_ascii_alphabetic() || c == '%')
        .unwrap_or(text.len());
    let (number, unit) = text.split_at(split);
    let number = number.trim();
    // not a repair: an unsigned number has no sign to strip (page 36's optional sign).
    let unsigned = number.strip_prefix(['+', '-']).unwrap_or(number);
    // `f64::from_str` also reads `inf`, `NaN` and exponents, none of which page 36 allows.
    if unsigned.is_empty() || !unsigned.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    // not a repair: a number that does not parse is refused (`None`), which the caller notes.
    let value: f64 = number.parse().ok()?;
    let per_unit = match unit.trim() {
        "" | "in" => POINTS_PER_INCH,
        "cm" => POINTS_PER_CM,
        "mm" => POINTS_PER_CM / 10.0,
        "pt" => 1.0,
        _ => return None,
    };
    Some(value * per_unit)
}

#[cfg(test)]
mod tests {
    use super::{Anchor, Font, POINTS_PER_INCH, Strategy, measurement};
    use crate::template::{Member, Noted, Template};
    use crate::xml::parse;

    fn close(a: Option<f64>, b: f64) -> bool {
        a.is_some_and(|a| (a - b).abs() < 1e-9)
    }

    /// Pages 36–37: `1in`, `-5.5cm`, `30pt` and a bare `0`; a bare number is inches; an inch is
    /// 2.54 cm and 72 points; `em` and `%` are relative, and no absolute measurement.
    #[test]
    fn a_measurement_is_read_in_page_37_s_units() {
        assert!(close(measurement("1in"), 72.0));
        assert!(close(measurement("-5.5cm"), -5.5 * 72.0 / 2.54));
        assert!(close(measurement("30pt"), 30.0));
        assert!(close(measurement("0"), 0.0));
        assert!(close(measurement("3.5"), 3.5 * POINTS_PER_INCH));
        assert!(close(measurement("25.4mm"), 72.0));
        assert!(close(measurement("+2cm"), 2.0 * 72.0 / 2.54));
        for refused in ["2em", "50%", "1ft", "in", "", "NaN", "1e3in", "inf"] {
            assert_eq!(measurement(refused), None, "{refused:?}");
        }
    }

    /// Page 728's nine anchor points, as fractions of the extent across and down.
    #[test]
    fn an_anchor_is_a_point_of_the_nominal_extent() {
        assert_eq!(Anchor::TopLeft.fractions(), (0.0, 0.0));
        assert_eq!(Anchor::MiddleCenter.fractions(), (0.5, 0.5));
        assert_eq!(Anchor::BottomRight.fractions(), (1.0, 1.0));
        assert_eq!(Anchor::TopCenter.fractions(), (0.5, 0.0));
        assert_eq!(Anchor::MiddleLeft.fractions(), (0.0, 0.5));
    }

    /// Page 730: an empty `w` is an absent one, and the axis grows; page 276: `-1` is undefined,
    /// so it is read as absent and noted; pages 277 and 731: a `maxW` of zero is no limit; page
    /// 776: the insets; page 268: `layout`; page 743: Courier at ten points where no `font` is.
    #[test]
    fn a_container_s_box_model_and_font_are_read_as_the_reference_gives_them() {
        let tree = parse(
            "<template><subform name=\"s\" w=\"\" h=\"-1\" maxW=\"0\" minH=\"2cm\" \
             layout=\"tb\"><margin topInset=\"1pt\" rightInset=\"2pt\"/><draw name=\"d\">\
             <font typeface=\"Myriad Pro\" size=\"9pt\" weight=\"bold\"/></draw>\
             </subform></template>"
                .as_bytes(),
        )
        .expect("well formed");
        let (template, noted) = Template::read_noting(&tree, 0);
        assert_eq!(noted, [Noted::AttributeUnusable]);
        let subform = template.get(0).expect("the subform is read");
        let model = &subform.box_model;
        assert_eq!((model.w, model.h, model.max_w), (None, None, None));
        assert!((model.min_h - 72.0 * 2.0 / 2.54).abs() < 1e-9);
        assert_eq!((model.margin.top, model.margin.right), (1.0, 2.0));
        assert_eq!(model.strategy, Strategy::Flowed("tb".to_owned()));
        assert_eq!(subform.font, Font::default());
        assert_eq!(subform.members, [Member::Draw(0)]);
        let draw = template.draw(0).expect("the draw is read");
        assert_eq!(
            (draw.font.typeface.as_str(), draw.font.size, draw.font.bold),
            ("Myriad Pro", 9.0, true)
        );
    }
}
