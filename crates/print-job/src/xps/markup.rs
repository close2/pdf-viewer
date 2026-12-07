//! The few pieces of ECMA-388 markup syntax the writer and the reader share: numbers, matrices,
//! colours and the abbreviated geometry syntax.
//!
//! Each writer here has its reader beside it, because the read-back half of check 3 (ADR 4428)
//! is only a check if the two agree about every character: a number is written in the shortest
//! form that reads back as the same `f32` (Rust's `Display` for floating point never uses an
//! exponent, which ECMA-388's `ST_Double` would also admit), so a coordinate survives the package
//! bit for bit.

use std::fmt::Write as _;

use pdf_render::paint::Color;
use pdf_render::{FillRule, Path, PathCommand, Point, Shading, Transform};

/// ECMA-388 section 18.2's Table 18–1: "Largest and smallest coordinate values", ±10¹².
pub(crate) const LARGEST_COORDINATE: f32 = 1.0e12;

/// ECMA-388 section 18.2's Table 18–1: "Total number of points in a geometry", 100 000.
pub(crate) const MOST_POINTS: usize = 100_000;

/// ECMA-388 section 18.2's Table 18–1: "Total number of elements per page", 1 000 000.
pub(crate) const MOST_ELEMENTS: usize = 1_000_000;

/// Why a piece of markup did not read as what the writer writes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{what} does not read: {text:?}")]
pub struct SyntaxError {
    /// What was being read.
    pub what: &'static str,
    /// The text, cut to a length a message can carry.
    pub text: String,
}

pub(crate) fn syntax(what: &'static str, text: &str) -> SyntaxError {
    SyntaxError {
        what,
        text: text.chars().take(80).collect(),
    }
}

/// Whether a value is one ECMA-388's Table 18–1 lets a consumer hold.
pub(crate) fn representable(value: f32) -> bool {
    value.is_finite() && value.abs() <= LARGEST_COORDINATE
}

/// ECMA-388 section 19's `ST_RscRefMatrix` in its matrix form, `m11,m12,m21,m22,offsetX,offsetY`.
///
/// Section 14.4.1 applies it to a row vector, `x' = m11·x + m21·y + offsetX`, which is ISO 32000-2
/// §8.3.3's `[a b c d e f]` in the same order, so the six numbers are written as they stand.
pub(crate) fn matrix(transform: Transform) -> String {
    let Transform { a, b, c, d, e, f } = transform;
    format!("{a},{b},{c},{d},{e},{f}")
}

pub(crate) fn parse_matrix(text: &str) -> Result<Transform, SyntaxError> {
    let numbers = numbers(text).ok_or_else(|| syntax("a matrix", text))?;
    match numbers.as_slice() {
        &[xx, xy, yx, yy, dx, dy] => Ok(Transform::new(xx, xy, yx, yy, dx, dy)),
        _ => Err(syntax("a matrix", text)),
    }
}

/// Every number in `text`, separated by commas or spaces.
pub(crate) fn numbers(text: &str) -> Option<Vec<f32>> {
    text.split([',', ' '])
        .filter(|piece| !piece.is_empty())
        .map(|piece| piece.parse::<f32>().ok())
        .collect()
}

/// One colour channel as ECMA-388 section 15.2's two hexadecimal digits: the nearest of the 256
/// levels, which is how `render-cpu` rounds a channel into its raster.
pub(crate) fn level(channel: f32) -> u8 {
    let scaled = (channel.clamp(0.0, 1.0) * 255.0).round();
    // `scaled` lies in 0.0..=255.0 by the clamp, so the cast neither truncates nor wraps.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0..=255 above"
    )]
    let byte = scaled as u8;
    byte
}

/// The colour as section 15.2's `#AARRGGBB` with the alpha opaque, and the colour's own alpha
/// apart, for the element's `Opacity`.
///
/// Opacity is written as a number rather than as the colour's two alpha digits because section
/// 14.1's `Opacity` multiplies the element's alpha exactly as the colour's alpha would for a path
/// that is only filled or only stroked, and a number carries the list's alpha without rounding
/// it to 256 levels (ADR 4447).
pub(crate) fn colour(color: Color) -> (String, f32) {
    let text = format!(
        "#FF{:02X}{:02X}{:02X}",
        level(color.r),
        level(color.g),
        level(color.b)
    );
    (text, color.a)
}

pub(crate) fn parse_colour(text: &str, opacity: f32) -> Result<Color, SyntaxError> {
    let digits = text
        .strip_prefix("#FF")
        .filter(|digits| digits.len() == 6)
        .ok_or_else(|| syntax("a colour", text))?;
    let channel = |at: usize| {
        digits
            .get(at..at.saturating_add(2))
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
            .map(|byte| f32::from(byte) / 255.0)
            .ok_or_else(|| syntax("a colour", text))
    };
    Ok(Color {
        r: channel(0)?,
        g: channel(2)?,
        b: channel(4)?,
        a: opacity,
    })
}

/// A gradient stop's `#AARRGGBB` (section 15.2), its alpha times the path's `opacity`.
pub(crate) fn parse_stop_colour(text: &str, opacity: f32) -> Result<Color, SyntaxError> {
    let (alpha, rest) = match (text.strip_prefix("#FF"), text.strip_prefix("#00")) {
        (Some(rest), _) => (opacity, rest),
        (None, Some(rest)) => (0.0, rest),
        _ => return Err(syntax("a stop colour", text)),
    };
    parse_colour(&format!("#FF{rest}"), alpha)
}

/// The number of points a path states, which section 18.2 bounds per geometry.
pub(crate) fn point_count(path: &Path) -> usize {
    path.commands()
        .iter()
        .map(|command| match command {
            PathCommand::MoveTo(_) | PathCommand::LineTo(_) => 1,
            PathCommand::CurveTo(..) => 3,
            PathCommand::Close => 0,
        })
        .sum()
}

/// Whether every point of `path` is one section 18.2 lets a consumer hold.
pub(crate) fn path_representable(path: &Path) -> bool {
    path.commands().iter().all(|command| match command {
        PathCommand::MoveTo(p) | PathCommand::LineTo(p) => point_representable(*p),
        PathCommand::CurveTo(a, b, c) => [a, b, c].iter().all(|p| point_representable(**p)),
        PathCommand::Close => true,
    })
}

fn point_representable(p: Point) -> bool {
    representable(p.x) && representable(p.y)
}

/// Section 11.2.3's abbreviated geometry syntax: `M`, `L`, `C` and `Z`, each command with its
/// letter, preceded by `F0` (even-odd) or `F1` (nonzero) where the geometry is a `Path`'s `Data`
/// and stated with no fill rule where a `PathGeometry`'s `Figures` carries it as an attribute
/// (section 11.2.1.3: the `F` command is "not allowed in the Figures attribute").
///
/// No segment of no length is written, whatever the geometry paints: section 11.2.2.1 asks that
/// "Line segments and curve segments SHOULD NOT be specified as zero-length" \[S4.1], and leaving
/// one out changes no area a fill or a clip encloses and no set a stroke covers
/// (`figures::without_zero_length`, ADRs 4783 and 4809).
pub(crate) fn path_data(path: &Path, fill_rule: Option<FillRule>) -> String {
    let without = super::figures::without_zero_length(path);
    let path = without.as_ref().unwrap_or(path);
    let mut out = String::new();
    match fill_rule {
        Some(FillRule::EvenOdd) => out.push_str("F0 "),
        Some(FillRule::NonZero) => out.push_str("F1 "),
        None => {}
    }
    for command in path.commands() {
        // Writing to a `String` cannot fail.
        let _ = match command {
            PathCommand::MoveTo(p) => write!(out, "M{},{} ", p.x, p.y),
            PathCommand::LineTo(p) => write!(out, "L{},{} ", p.x, p.y),
            PathCommand::CurveTo(a, b, c) => {
                write!(out, "C{},{} {},{} {},{} ", a.x, a.y, b.x, b.y, c.x, c.y)
            }
            PathCommand::Close => write!(out, "Z "),
        };
    }
    out.truncate(out.trim_end().len());
    out
}

/// The fill rule as section 11.2.1's `FillRule` attribute value.
pub(crate) fn fill_rule_name(rule: FillRule) -> &'static str {
    match rule {
        FillRule::EvenOdd => "EvenOdd",
        FillRule::NonZero => "NonZero",
    }
}

pub(crate) fn parse_fill_rule(text: &str) -> Result<FillRule, SyntaxError> {
    match text {
        "EvenOdd" => Ok(FillRule::EvenOdd),
        "NonZero" => Ok(FillRule::NonZero),
        _ => Err(syntax("a fill rule", text)),
    }
}

/// Reads what [`path_data`] writes, and its fill rule where it states one.
pub(crate) fn parse_path_data(text: &str) -> Result<(Option<FillRule>, Path), SyntaxError> {
    let mut path = Path::new();
    let mut fill_rule = None;
    let mut tokens = text.split(' ').filter(|t| !t.is_empty()).peekable();
    if let Some(first) = tokens.peek()
        && let Some(rule) = first.strip_prefix('F')
    {
        fill_rule = Some(match rule {
            "0" => FillRule::EvenOdd,
            "1" => FillRule::NonZero,
            _ => return Err(syntax("geometry", text)),
        });
        tokens.next();
    }
    while let Some(token) = tokens.next() {
        let mut chars = token.chars();
        let letter = chars.next().ok_or_else(|| syntax("geometry", text))?;
        let rest = chars.as_str();
        match letter {
            'M' => path.push(PathCommand::MoveTo(point(rest, text)?)),
            'L' => path.push(PathCommand::LineTo(point(rest, text)?)),
            'C' => {
                let a = point(rest, text)?;
                let b = point(tokens.next().unwrap_or_default(), text)?;
                let c = point(tokens.next().unwrap_or_default(), text)?;
                path.push(PathCommand::CurveTo(a, b, c));
            }
            'Z' if rest.is_empty() => path.push(PathCommand::Close),
            _ => return Err(syntax("geometry", text)),
        }
    }
    Ok((fill_rule, path))
}

fn point(pair: &str, text: &str) -> Result<Point, SyntaxError> {
    let (x, y) = pair
        .split_once(',')
        .ok_or_else(|| syntax("a point", text))?;
    match (x.parse::<f32>(), y.parse::<f32>()) {
        (Ok(x), Ok(y)) => Ok(Point::new(x, y)),
        _ => Err(syntax("a point", text)),
    }
}

/// An attribute value with XML 1.0's references resolved: the five predefined entities and
/// character references, which the writer uses in a run's `UnicodeString` (`runs`), and nothing
/// else. `None` for any other `&`.
pub(crate) fn unescape(text: &str) -> Option<String> {
    if !text.contains('&') {
        return Some(text.to_owned());
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(rest.get(..at)?);
        let (reference, after) = rest.get(at..)?.strip_prefix('&')?.split_once(';')?;
        let character = match reference {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let number = reference.strip_prefix('#')?;
                let value = match number.strip_prefix('x') {
                    Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                    None => number.parse().ok()?,
                };
                char::from_u32(value)?
            }
        };
        out.push(character);
        rest = after;
    }
    out.push_str(rest);
    Some(out)
}

/// `shading` as the brush of an element whose own space `element` maps into the list's, `None`
/// where that map is singular (ADR 4840).
///
/// A display list's shading is placed by its own transform into the *list's* space, not the
/// command's: the oracle draws it under the page's transform alone (`pdf_render::Shading`'s
/// `transform`), as §8.7.2 fixes a pattern to the page's default space "independent of the
/// transformation in effect at the time the pattern is used" — a glyph and a path under a
/// `cm` see one field. ECMA-388 section 13 defines a brush "relative to a coordinate space",
/// the space of the element it fills, its `RenderTransform` included; so the brush writers,
/// which state a shading in the command's space, are handed it carried there by the inverse of
/// `element`.
pub(crate) fn in_element_space(shading: &Shading, element: Transform) -> Option<Shading> {
    Some(Shading {
        transform: shading.transform.then(element.invert()?),
        ..shading.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_reads_back_bit_for_bit() {
        let mut path = Path::new();
        path.push(PathCommand::MoveTo(Point::new(0.1, -3.333_333_3)));
        path.push(PathCommand::LineTo(Point::new(1.0e-7, 7.0)));
        path.push(PathCommand::CurveTo(
            Point::new(1.5, 2.5),
            Point::new(f32::MIN_POSITIVE, 3.0),
            Point::new(-0.0, 1.0e11),
        ));
        path.push(PathCommand::Close);
        for rule in [Some(FillRule::EvenOdd), Some(FillRule::NonZero), None] {
            let text = path_data(&path, rule);
            let read = parse_path_data(&text);
            assert_eq!(read, Ok((rule, path.clone())), "{text}");
        }
    }

    #[test]
    fn a_matrix_reads_back_bit_for_bit() {
        let transform = Transform::new(0.1, 0.2, -0.3, 1.0 / 3.0, 595.276, -841.89);
        assert_eq!(parse_matrix(&matrix(transform)), Ok(transform));
    }

    #[test]
    fn a_colour_is_its_nearest_level_and_its_alpha_is_exact() {
        let (text, alpha) = colour(Color {
            r: 1.0,
            g: 0.5,
            b: 0.0,
            a: 0.3,
        });
        assert_eq!(text, "#FFFF8000");
        assert!((alpha - 0.3).abs() < f32::EPSILON);
    }
}
