//! An XPS package read back into display lists: the half of check 3 that runs on any machine
//! (ADR 4428 point 1).
//!
//! **It reads what [`super::write()`] writes, and refuses everything else.** It is not an XPS
//! consumer: it is the inverse of one writer, so that `render-cpu` can draw what the package says
//! and the drawing be compared with the oracle's. Every construct the writer emits has exactly one
//! reading here, and markup in any other shape is a [`ReadError`], never a guess.
//!
//! What ECMA-388 leaves to its consumer is decided once, as the writer's markup assumes it:
//! every image is read as smoothed (`/Interpolate true`), since section 18 states no filter and a
//! consumer resamples as it likes; and a group canvas is read as isolated, non-knockout and
//! `Normal`, which is section 18.5's composition.
//!
//! The package is bytes handed over from elsewhere, so every size is bounded by [`Limits`]: the
//! inflated parts, the decoded images, the elements and their depth.

use std::collections::HashMap;
use std::sync::Arc;

use pdf_render::paint::{BlendMode, Image, ImageSource, SampleAlpha};
use pdf_render::{
    Clip, ClipId, Command, DisplayList, FillRule, LineCap, LineJoin, Paint, Path, Rect, Size,
    SoftMask, SoftMaskId, SoftMaskKind, Stroke, Transform,
};

use super::markup::{self, SyntaxError, parse_colour, parse_matrix, parse_path_data};
use super::names;
use super::zip::{self, ZipError};

/// The bounds a read keeps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The most bytes all parts may inflate to together.
    pub package_bytes: u64,
    /// The most bytes one image may decode to.
    pub image_bytes: usize,
    /// The most elements one part may hold.
    pub elements: usize,
    /// The deepest element nesting one part may hold.
    pub depth: usize,
}

impl Default for Limits {
    /// Four gibibytes of parts, a gibibyte per image, ECMA-388 section 18.2's million elements a
    /// page, and nesting enough for its sixteen canvases with their property elements.
    fn default() -> Self {
        Self {
            package_bytes: 4 << 30,
            image_bytes: 1 << 30,
            elements: 1_000_000,
            depth: 256,
        }
    }
}

/// Why a package did not read.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ReadError {
    /// The container is not one the writer makes.
    #[error(transparent)]
    Zip(#[from] ZipError),
    /// A part the package's relationships name is not in it.
    #[error("the part {0} is missing")]
    Missing(String),
    /// A part is not well-formed XML, or not UTF-8.
    #[error("the part {part} is not XML this writer makes: {reason}")]
    Xml {
        /// Which part.
        part: String,
        /// What the tokenizer said.
        reason: String,
    },
    /// A part holds more elements, or deeper, than [`Limits`] allows.
    #[error("the part {0} is past the reader's limits")]
    PastLimits(String),
    /// An element or attribute the writer never writes.
    #[error("unexpected markup: {0}")]
    Unexpected(String),
    /// A value in an attribute.
    #[error(transparent)]
    Syntax(#[from] SyntaxError),
    /// An image part.
    #[error("the image {part} does not decode: {reason}")]
    Image {
        /// Which part.
        part: String,
        /// What the decoder said.
        reason: String,
    },
    /// A page's clip or soft mask table is full.
    #[error("a page's clip or mask table is full")]
    Table,
}

/// A part's XML as a tree: the element's local name (with any `x:` prefix kept, as `x:Key`),
/// its attributes and its children.
#[derive(Debug, Default)]
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<Element>,
}

impl Element {
    fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    fn required(&self, name: &str) -> Result<&str, ReadError> {
        self.attribute(name)
            .ok_or_else(|| ReadError::Unexpected(format!("<{}> without {name}", self.name)))
    }

    fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|child| child.name == name)
    }

    /// Fails on any attribute outside `allowed`, so that markup the writer never writes is
    /// refused rather than half-read.
    fn only(&self, allowed: &[&str]) -> Result<(), ReadError> {
        match self
            .attributes
            .iter()
            .find(|(key, _)| !allowed.contains(&key.as_str()))
        {
            Some((key, _)) => Err(ReadError::Unexpected(format!("<{}> with {key}", self.name))),
            None => Ok(()),
        }
    }
}

/// Reads every page of the package's first document.
///
/// # Errors
///
/// [`ReadError`]: a container, part, element, attribute or image the writer does not make, or a
/// package past `limits`.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<Vec<DisplayList>, ReadError> {
    let parts: HashMap<String, Vec<u8>> = zip::read(bytes, limits.package_bytes)?
        .into_iter()
        .map(|entry| (format!("/{}", entry.name), entry.data))
        .collect();
    let part = |name: &str| -> Result<Element, ReadError> {
        let data = parts
            .get(name)
            .ok_or_else(|| ReadError::Missing(name.to_owned()))?;
        parse(name, data, limits)
    };
    let root = part(names::ROOT_RELATIONSHIPS)?;
    let sequence_name = root
        .children
        .iter()
        .find(|r| r.attribute("Type") == Some(names::START_PART))
        .and_then(|r| r.attribute("Target"))
        .ok_or_else(|| ReadError::Missing("the StartPart relationship".to_owned()))?
        .to_owned();
    let sequence = part(&sequence_name)?;
    let document_name = sequence
        .child("DocumentReference")
        .and_then(|reference| reference.attribute("Source"))
        .ok_or_else(|| ReadError::Missing("a DocumentReference".to_owned()))?;
    let document = part(&resolve(&sequence_name, document_name))?;
    let document_name = resolve(&sequence_name, document_name);
    let mut lists = Vec::new();
    for content in &document.children {
        if content.name != "PageContent" {
            return Err(ReadError::Unexpected(content.name.clone()));
        }
        let page_name = resolve(&document_name, content.required("Source")?);
        let page = part(&page_name)?;
        let images = |source: &str| -> Result<(u32, u32, Vec<u8>), ReadError> {
            let name = resolve(&page_name, source);
            let data = parts
                .get(&name)
                .ok_or_else(|| ReadError::Missing(name.clone()))?;
            crate::image::decode(data, limits.image_bytes)
                .map_err(|reason| ReadError::Image { part: name, reason })
        };
        lists.push(PageReader::read(&page, &images)?);
    }
    Ok(lists)
}

/// A part name relative to the part `from` names, as OPC resolves a relative reference.
fn resolve(from: &str, target: &str) -> String {
    if target.starts_with('/') {
        return target.to_owned();
    }
    let base = from.rsplit_once('/').map_or("", |(directory, _)| directory);
    format!("{base}/{target}")
}

/// The part as a tree, refusing a document past the limits.
fn parse(name: &str, data: &[u8], limits: &Limits) -> Result<Element, ReadError> {
    let xml_error = |reason: String| ReadError::Xml {
        part: name.to_owned(),
        reason,
    };
    let text = std::str::from_utf8(data).map_err(|error| xml_error(error.to_string()))?;
    let mut stack: Vec<Element> = vec![Element::default()];
    let mut count = 0_usize;
    for token in xmlparser::Tokenizer::from(text) {
        let token = token.map_err(|error| xml_error(error.to_string()))?;
        match token {
            xmlparser::Token::ElementStart { prefix, local, .. } => {
                count = count.saturating_add(1);
                if count > limits.elements || stack.len() > limits.depth {
                    return Err(ReadError::PastLimits(name.to_owned()));
                }
                let name = if prefix.is_empty() {
                    local.as_str().to_owned()
                } else {
                    format!("{}:{}", prefix.as_str(), local.as_str())
                };
                stack.push(Element {
                    name,
                    ..Element::default()
                });
            }
            xmlparser::Token::Attribute {
                prefix,
                local,
                value,
                ..
            } => {
                if value.as_str().contains('&') {
                    return Err(xml_error("an entity reference".to_owned()));
                }
                let key = if prefix.is_empty() {
                    local.as_str().to_owned()
                } else {
                    format!("{}:{}", prefix.as_str(), local.as_str())
                };
                if let Some(element) = stack.last_mut() {
                    element.attributes.push((key, value.as_str().to_owned()));
                }
            }
            xmlparser::Token::ElementEnd { end, .. } => {
                if matches!(end, xmlparser::ElementEnd::Open) {
                    continue;
                }
                let element = stack
                    .pop()
                    .filter(|_| !stack.is_empty())
                    .ok_or_else(|| xml_error("an unbalanced end tag".to_owned()))?;
                if let Some(parent) = stack.last_mut() {
                    parent.children.push(element);
                }
            }
            xmlparser::Token::Text { text } if text.as_str().trim().is_empty() => {}
            xmlparser::Token::Declaration { .. } => {}
            _ => return Err(xml_error("content the writer never writes".to_owned())),
        }
    }
    let mut document = stack
        .pop()
        .filter(|_| stack.is_empty())
        .ok_or_else(|| xml_error("an unclosed element".to_owned()))?;
    match document.children.len() {
        1 => Ok(document.children.remove(0)),
        _ => Err(xml_error("not one root element".to_owned())),
    }
}

/// Decodes an image part by its `ImageSource`.
type Images<'a> = dyn Fn(&str) -> Result<(u32, u32, Vec<u8>), ReadError> + 'a;

struct PageReader<'a> {
    list: DisplayList,
    resources: HashMap<String, (FillRule, Arc<Path>)>,
    images: &'a Images<'a>,
}

impl<'a> PageReader<'a> {
    fn read(page: &Element, images: &'a Images<'a>) -> Result<DisplayList, ReadError> {
        if page.name != "FixedPage" {
            return Err(ReadError::Unexpected(page.name.clone()));
        }
        let points = |name: &str| -> Result<f32, ReadError> {
            let units: f64 = page
                .required(name)?
                .parse()
                .map_err(|_| markup::syntax("a page size", name))?;
            // The writer stated the list's `f32` times 4/3 in `f64`; the quotient rounds back.
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the writer's own f32, scaled and scaled back"
            )]
            let points = (units / names::UNITS_PER_POINT) as f32;
            Ok(points)
        };
        let mut reader = PageReader {
            list: DisplayList::new(Size::new(points("Width")?, points("Height")?)),
            resources: HashMap::new(),
            images,
        };
        let mut root = None;
        for child in &page.children {
            match child.name.as_str() {
                "FixedPage.Resources" => reader.resources(child)?,
                "Canvas" if root.is_none() => root = Some(child),
                _ => return Err(ReadError::Unexpected(child.name.clone())),
            }
        }
        let root = root.ok_or_else(|| ReadError::Missing("the page's root canvas".to_owned()))?;
        root.only(&["RenderTransform"])?;
        let height = f64::from(reader.list.page_size.height) * names::UNITS_PER_POINT;
        let expected = [
            names::UNITS_PER_POINT,
            0.0,
            0.0,
            -names::UNITS_PER_POINT,
            0.0,
            height,
        ];
        let stated: Vec<f64> = root
            .required("RenderTransform")?
            .split(',')
            .map(str::parse::<f64>)
            .collect::<Result<_, _>>()
            .map_err(|_| markup::syntax("the root transform", "RenderTransform"))?;
        let flips = stated.len() == 6
            && stated.iter().zip(expected).all(|(stated, expected)| {
                (stated - expected).abs() <= 1e-6 * expected.abs().max(1.0)
            });
        if !flips {
            return Err(ReadError::Unexpected(
                "a root canvas that is not the page's flip into page units".to_owned(),
            ));
        }
        let commands = reader.root(root)?;
        for command in commands {
            reader.list.push(command);
        }
        Ok(reader.list)
    }

    fn resources(&mut self, element: &Element) -> Result<(), ReadError> {
        let dictionary = element
            .child("ResourceDictionary")
            .ok_or_else(|| ReadError::Unexpected("resources without a dictionary".to_owned()))?;
        for geometry in &dictionary.children {
            if geometry.name != "PathGeometry" {
                return Err(ReadError::Unexpected(geometry.name.clone()));
            }
            geometry.only(&["x:Key", "FillRule", "Figures"])?;
            let rule = markup::parse_fill_rule(geometry.required("FillRule")?)?;
            let (_, path) = parse_path_data(geometry.required("Figures")?)?;
            self.resources.insert(
                geometry.required("x:Key")?.to_owned(),
                (rule, Arc::new(path)),
            );
        }
        Ok(())
    }

    /// The root canvas: its content clip, then the page's commands.
    fn root(&mut self, root: &Element) -> Result<Vec<Command>, ReadError> {
        let mut children = root.children.iter().peekable();
        if let Some(clip) = children.next_if(|child| child.name == "Canvas.Clip") {
            let geometry = clip
                .child("PathGeometry")
                .ok_or_else(|| ReadError::Unexpected("a clip without geometry".to_owned()))?;
            let (_, path) = parse_path_data(geometry.required("Figures")?)?;
            let hull = path
                .hull()
                .ok_or_else(|| ReadError::Unexpected("an empty content clip".to_owned()))?;
            self.list
                .set_content_clip(Rect::from_corners(hull.min, hull.max));
        }
        let rest: Vec<&Element> = children.collect();
        self.scope(&rest, None)
    }

    /// The commands of one scope — the page, a group's elements or a mask's — under the clip
    /// chain `clip` the scope's own canvases have opened.
    fn scope(
        &mut self,
        elements: &[&Element],
        clip: Option<ClipId>,
    ) -> Result<Vec<Command>, ReadError> {
        let mut commands = Vec::new();
        for element in elements {
            self.element(element, clip, &mut commands)?;
        }
        Ok(commands)
    }

    fn element(
        &mut self,
        element: &Element,
        clip: Option<ClipId>,
        out: &mut Vec<Command>,
    ) -> Result<(), ReadError> {
        match element.name.as_str() {
            "Path" => out.push(self.path(element, clip, None)?),
            "Canvas" if element.attribute("Opacity").is_some() => {
                element.only(&["Opacity"])?;
                let alpha = number(element.required("Opacity")?)?;
                let (mask, rest) = self.split_mask(element)?;
                let commands = self.scope(&rest, None)?;
                out.push(Command::Group {
                    commands,
                    alpha,
                    clip,
                    mask,
                    blend: BlendMode::Normal,
                    isolated: true,
                    knockout: false,
                    alpha_is_shape: false,
                    blending: None,
                });
            }
            "Canvas" => {
                element.only(&[])?;
                if let Some(geometry) = element.child("Canvas.Clip") {
                    let clip = self.clip(geometry, clip)?;
                    let rest: Vec<&Element> = element
                        .children
                        .iter()
                        .filter(|child| child.name != "Canvas.Clip")
                        .collect();
                    for child in rest {
                        self.element(child, Some(clip), out)?;
                    }
                } else {
                    let (mask, rest) = self.split_mask(element)?;
                    let (Some(mask), [path]) = (mask, rest.as_slice()) else {
                        return Err(ReadError::Unexpected(
                            "a canvas that is neither a clip, a group nor a mask".to_owned(),
                        ));
                    };
                    out.push(self.path(path, clip, Some(mask))?);
                }
            }
            other => return Err(ReadError::Unexpected(other.to_owned())),
        }
        Ok(())
    }

    /// A canvas's `OpacityMask`, read into the list's mask table, and the canvas's other children.
    fn split_mask<'e>(
        &mut self,
        element: &'e Element,
    ) -> Result<(Option<SoftMaskId>, Vec<&'e Element>), ReadError> {
        let rest: Vec<&Element> = element
            .children
            .iter()
            .filter(|child| child.name != "Canvas.OpacityMask")
            .collect();
        let Some(mask) = element.child("Canvas.OpacityMask") else {
            return Ok((None, rest));
        };
        let visual = mask
            .child("VisualBrush")
            .and_then(|brush| brush.child("VisualBrush.Visual"))
            .and_then(|visual| visual.child("Canvas"))
            .ok_or_else(|| ReadError::Unexpected("a mask that is not a visual brush".to_owned()))?;
        let inner: Vec<&Element> = visual.children.iter().collect();
        let commands = self.scope(&inner, None)?;
        let id = self
            .list
            .add_soft_mask(SoftMask {
                commands,
                kind: SoftMaskKind::Alpha,
                transfer: None,
                luminance: None,
                black: None,
            })
            .map_err(|_| ReadError::Table)?;
        Ok((Some(id), rest))
    }

    fn clip(&mut self, element: &Element, parent: Option<ClipId>) -> Result<ClipId, ReadError> {
        let geometry = element
            .child("PathGeometry")
            .ok_or_else(|| ReadError::Unexpected("a clip without geometry".to_owned()))?;
        geometry.only(&["FillRule", "Transform", "Figures"])?;
        let (_, path) = parse_path_data(geometry.required("Figures")?)?;
        self.list
            .add_clip(Clip {
                path,
                transform: parse_matrix(geometry.required("Transform")?)?,
                fill_rule: markup::parse_fill_rule(geometry.required("FillRule")?)?,
                parent,
            })
            .map_err(|_| ReadError::Table)
    }

    /// A `<Path>`: a fill, a stroke, or an image over the unit square.
    fn path(
        &self,
        element: &Element,
        clip: Option<ClipId>,
        mask: Option<SoftMaskId>,
    ) -> Result<Command, ReadError> {
        if element.name != "Path" {
            return Err(ReadError::Unexpected(element.name.clone()));
        }
        let alpha = element.attribute("Opacity").map_or(Ok(1.0), number)?;
        let transform = element
            .attribute("RenderTransform")
            .map_or(Ok(Transform::IDENTITY), parse_matrix)?;
        let (rule, path) = self.data(element.required("Data")?)?;
        if let Some(fill) = element.attribute("Fill") {
            element.only(&["Data", "Fill", "Opacity", "RenderTransform"])?;
            return Ok(Command::Fill {
                path,
                transform,
                fill_rule: rule.unwrap_or(FillRule::EvenOdd),
                paint: Paint::Solid(parse_colour(fill, alpha)?),
                clip,
                mask,
                blend: BlendMode::Normal,
            });
        }
        if let Some(colour) = element.attribute("Stroke") {
            return Ok(Command::Stroke {
                path,
                transform,
                stroke: pen(element)?,
                paint: Paint::Solid(parse_colour(colour, alpha)?),
                clip,
                mask,
                blend: BlendMode::Normal,
            });
        }
        element.only(&["Data", "Opacity", "RenderTransform"])?;
        let brush = element
            .child("Path.Fill")
            .and_then(|fill| fill.child("ImageBrush"))
            .ok_or_else(|| ReadError::Unexpected("a path with no brush".to_owned()))?;
        let (width, height, data) = (self.images)(brush.required("ImageSource")?)?;
        if brush.required("Viewbox")? != format!("0,0,{width},{height}") {
            return Err(ReadError::Unexpected(
                "a viewbox not the image's own".to_owned(),
            ));
        }
        let opaque = data
            .as_chunks::<4>()
            .0
            .iter()
            .all(|sample| sample[3] == 255);
        Ok(Command::Image {
            image: ImageSource::Decoded(Image {
                width,
                height,
                data: data.into(),
                interpolate: true,
                sample_alpha: if opaque {
                    SampleAlpha::Shape
                } else {
                    SampleAlpha::Opacity
                },
            }),
            transform,
            alpha,
            clip,
            mask,
            blend: BlendMode::Normal,
        })
    }

    /// A `Data` attribute: a resource reference or inline geometry.
    fn data(&self, text: &str) -> Result<(Option<FillRule>, Arc<Path>), ReadError> {
        if let Some(key) = text
            .strip_prefix("{StaticResource ")
            .and_then(|rest| rest.strip_suffix('}'))
        {
            let (rule, path) = self
                .resources
                .get(key)
                .ok_or_else(|| ReadError::Missing(format!("the resource {key}")))?;
            return Ok((Some(*rule), Arc::clone(path)));
        }
        let (rule, path) = parse_path_data(text)?;
        Ok((rule, Arc::new(path)))
    }
}

fn number(text: &str) -> Result<f32, ReadError> {
    text.parse::<f32>()
        .map_err(|_| ReadError::Syntax(markup::syntax("a number", text)))
}

/// Section 18.6's pen back into §8.4.3's parameters.
fn pen(element: &Element) -> Result<Stroke, ReadError> {
    element.only(&[
        "Data",
        "Stroke",
        "Opacity",
        "RenderTransform",
        "StrokeThickness",
        "StrokeStartLineCap",
        "StrokeEndLineCap",
        "StrokeDashCap",
        "StrokeLineJoin",
        "StrokeMiterLimit",
        "StrokeDashArray",
        "StrokeDashOffset",
    ])?;
    let width = number(element.required("StrokeThickness")?)?;
    let cap = match element.required("StrokeStartLineCap")? {
        "Flat" => LineCap::Butt,
        "Round" => LineCap::Round,
        "Square" => LineCap::Square,
        other => return Err(ReadError::Unexpected(format!("a cap {other}"))),
    };
    let join = match element.required("StrokeLineJoin")? {
        "Miter" => LineJoin::Miter,
        "Bevel" => LineJoin::Bevel,
        "Round" => LineJoin::Round,
        other => return Err(ReadError::Unexpected(format!("a join {other}"))),
    };
    let miter_limit = element
        .attribute("StrokeMiterLimit")
        .map_or(Ok(10.0), number)?;
    let thickness = f64::from(width);
    let multiple = |text: &str| -> Result<f32, ReadError> {
        let value: f64 = text.parse().map_err(|_| markup::syntax("a dash", text))?;
        // The writer divided the list's `f32` by the width in `f64`; the product rounds back.
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the writer's own f32, divided and multiplied back"
        )]
        let length = (value * thickness) as f32;
        Ok(length)
    };
    let dash_array = match element.attribute("StrokeDashArray") {
        Some(text) => text
            .split(' ')
            .filter(|piece| !piece.is_empty())
            .map(multiple)
            .collect::<Result<Vec<f32>, _>>()?,
        None => Vec::new(),
    };
    let dash_phase = element
        .attribute("StrokeDashOffset")
        .map_or(Ok(0.0), multiple)?;
    Ok(Stroke {
        width,
        adjust: false,
        cap,
        join,
        miter_limit,
        dash_array,
        dash_phase,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relative_reference_resolves_beside_its_part() {
        assert_eq!(
            resolve("/Documents/1/FixedDocument.fdoc", "Pages/1.fpage"),
            "/Documents/1/Pages/1.fpage"
        );
        assert_eq!(resolve("/a/b.fpage", "/c.png"), "/c.png");
    }

    #[test]
    fn bytes_that_are_not_a_package_are_refused() {
        assert!(read(b"not a zip", &Limits::default()).is_err());
        assert!(read(&[], &Limits::default()).is_err());
    }
}
