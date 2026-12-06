//! What a printed PDF fills its text with, read from its bytes by `pdf-syntax` alone (ADR 4745):
//! the first page's content stream, and every form it draws, walked operator by operator, with
//! the fill colour space and colour and the text rendering mode in force at each text-showing
//! operator, and at each path fill beside them.
//!
//! ```text
//! cargo run -p print-windows --example printed_colour -- <printed.pdf>
//! ```
//!
//! It answers ADR 4725's reopening question for the PDF "Microsoft Print to PDF" made of a run
//! printed in `ContextColor`: whether the text is shown in an `ICCBased` space (the driver kept the
//! colour, and a white reading is this tree's), in a device colour (the XPS print path converted
//! it, and the printed figures say to what), or with no fill at all (a rendering mode that does not
//! fill, §9.3.6's Table 104). It reads no font and no glyph, so that the answer does not pass
//! through the renderer whose reading is in question: the fill is decided by the colour operators
//! of §8.6.8's Table 73, the text rendering mode by `Tr` (§9.3.6), the state's saving and restoring
//! by `q` and `Q` (§8.4.2), and a form's own content by `Do` (§8.10).
//!
//! Prints one line per distinct state, `text` or `fill`, with how many operators drew in it.
#![expect(
    clippy::expect_used,
    clippy::print_stdout,
    reason = "a reading step: a file that does not open stops it loudly, and its figures are its \
              output"
)]

use std::collections::BTreeMap;

use pdf_syntax::{Dictionary, Document, Lexer, Object, Token};

/// How deep forms may draw forms before the walk stops, against a form that draws itself.
const MOST_FORM_DEPTH: usize = 16;

/// The graphics state's part this reading follows.
#[derive(Debug, Clone)]
struct State {
    /// The fill colour space, as the operator or the resource named it.
    space: String,
    /// The fill colour's operands, as written.
    colour: Vec<String>,
    /// §9.3.6's text rendering mode.
    rendering: i64,
}

impl Default for State {
    /// §8.4.1's Table 51: the fill colour space starts `DeviceGray` and its colour black, and
    /// §9.3.1's Table 102 the rendering mode 0.
    fn default() -> Self {
        Self {
            space: "DeviceGray".to_owned(),
            colour: vec!["0".to_owned()],
            rendering: 0,
        }
    }
}

/// A distinct state an operator drew in: `text` or `fill`, the space, the colour, the rendering
/// mode (a fill's is not read, and is written `-`).
type Seen = BTreeMap<(String, String, String, String), usize>;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: printed_colour <printed.pdf>");
    let bytes = std::fs::read(&path).expect("the file reads");
    let document = Document::open(bytes).expect("the file opens as a PDF");
    let page = first_page(&document).expect("the document has a page");
    let resources = inherited(&document, &page, "Resources")
        .and_then(|object| object.as_dict().cloned())
        .unwrap_or_default();
    let mut content = Vec::new();
    match document.resolve(&page.get("Contents").cloned().unwrap_or(Object::Null)) {
        Object::Array(parts) => {
            for part in parts.iter() {
                if let Some(stream) = document.resolve(part).as_stream() {
                    content.extend_from_slice(&decoded(&document, stream));
                    content.push(b'\n');
                }
            }
        }
        Object::Stream(stream) => content = decoded(&document, &stream),
        _ => {}
    }
    let mut seen = Seen::new();
    walk(
        &document,
        &content,
        &resources,
        State::default(),
        &mut seen,
        0,
    );
    println!("{path}: the first page's text-showing operators and path fills, by fill state");
    for ((kind, space, colour, rendering), count) in &seen {
        println!(
            "{kind:<5} {count:>5}  space {space}  colour [{colour}]  rendering mode {rendering}"
        );
    }
}

/// The stream's decoded bytes; a stream whose filters refuse it is read as empty, and said so.
fn decoded(document: &Document, stream: &pdf_syntax::Stream) -> Vec<u8> {
    if let Some(data) = document.decoded_stream_data(stream) {
        data.to_vec()
    } else {
        println!("a content stream did not decode, and is read as empty");
        Vec::new()
    }
}

/// The first leaf of the page tree (§7.7.3.2), following each node's first kid.
fn first_page(document: &Document) -> Option<Dictionary> {
    let catalog = document.catalog().ok()?;
    let mut node = document.get_key(&catalog, "Pages").as_dict()?.clone();
    for _ in 0..MOST_FORM_DEPTH {
        let Some(kids) = node.get("Kids") else {
            return Some(node);
        };
        let first = document.resolve(kids).as_array()?.first()?.clone();
        node = document.resolve(&first).as_dict()?.clone();
    }
    None
}

/// `key` on `page` or on the nearest ancestor that states it (§7.7.3.4's inheritance).
fn inherited(document: &Document, page: &Dictionary, key: &str) -> Option<Object> {
    let mut node = page.clone();
    for _ in 0..MOST_FORM_DEPTH {
        if let Some(value) = node.get(key) {
            return Some(document.resolve(value));
        }
        node = document.get_key(&node, "Parent").as_dict()?.clone();
    }
    None
}

/// How a `cs` operand names its space: a family name as itself, a resource by what it resolves
/// to — an `ICCBased` space with its `/N` and its stream's object number.
fn space_named(document: &Document, resources: &Dictionary, name: &[u8]) -> String {
    let name = String::from_utf8_lossy(name).into_owned();
    if matches!(
        name.as_str(),
        "DeviceGray" | "DeviceRGB" | "DeviceCMYK" | "Pattern"
    ) {
        return name;
    }
    let spaces = document.get_key(resources, "ColorSpace");
    let Some(spaces) = spaces.as_dict() else {
        return format!("/{name} (no /ColorSpace resource)");
    };
    let Some(stated) = spaces.get(&name) else {
        return format!("/{name} (not among the resources)");
    };
    let resolved = document.resolve(stated);
    let Some(array) = resolved.as_array() else {
        return match resolved.as_name() {
            Some(family) => format!("/{name} = {}", family.escaped()),
            None => format!("/{name} = a {}", resolved.type_name()),
        };
    };
    let family = array
        .first()
        .and_then(Object::as_name)
        .map_or_else(|| "?".to_owned(), pdf_syntax::Name::escaped);
    let Some(parameter) = array.get(1) else {
        return format!("/{name} = [{family}]");
    };
    let at = parameter
        .as_reference()
        .map_or_else(String::new, |id| format!(" object {}", id.number));
    let components = document
        .resolve(parameter)
        .as_stream()
        .and_then(|stream| stream.dict.get("N").and_then(Object::as_integer))
        .map_or_else(String::new, |n| format!(" /N {n}"));
    format!("/{name} = [{family}{at}{components}]")
}

/// Walks `content` from `state`, counting each text-showing operator and each path fill by the
/// state it drew in, and entering each form `Do` names.
fn walk(
    document: &Document,
    content: &[u8],
    resources: &Dictionary,
    state: State,
    seen: &mut Seen,
    depth: usize,
) {
    let mut state = state;
    let mut saved: Vec<State> = Vec::new();
    let mut operands: Vec<String> = Vec::new();
    let mut last_name: Option<Vec<u8>> = None;
    let mut nesting = 0_usize;
    let mut lexer = Lexer::new(content);
    while let Some(token) = lexer.next_token() {
        let word = match token {
            Token::Keyword(word) if nesting == 0 => word,
            Token::ArrayOpen | Token::DictOpen => {
                nesting = nesting.saturating_add(1);
                continue;
            }
            Token::ArrayClose | Token::DictClose => {
                nesting = nesting.saturating_sub(1);
                continue;
            }
            Token::Integer(value) => {
                operands.push(value.to_string());
                continue;
            }
            Token::Real(value) => {
                operands.push(value.to_string());
                continue;
            }
            Token::Name(name) => {
                operands.push(format!("/{}", String::from_utf8_lossy(&name)));
                last_name = Some(name);
                continue;
            }
            _ => continue,
        };
        match word {
            b"q" => saved.push(state.clone()),
            b"Q" => state = saved.pop().unwrap_or_default(),
            b"g" => set(&mut state, "DeviceGray", &operands),
            b"rg" => set(&mut state, "DeviceRGB", &operands),
            b"k" => set(&mut state, "DeviceCMYK", &operands),
            b"cs" => {
                let name = last_name.take().unwrap_or_default();
                let space = space_named(document, resources, &name);
                set(&mut state, &space, &[]);
            }
            b"sc" | b"scn" => state.colour.clone_from(&operands),
            b"Tr" => {
                state.rendering = operands
                    .last()
                    .and_then(|mode| mode.parse().ok())
                    .unwrap_or(state.rendering);
            }
            b"Tj" | b"TJ" | b"'" | b"\"" => note(seen, "text", &state, state.rendering.to_string()),
            b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*" => {
                note(seen, "fill", &state, "-".to_owned());
            }
            b"Do" if depth < MOST_FORM_DEPTH => {
                if let Some(name) = last_name.take() {
                    form(document, resources, &name, &state, seen, depth);
                }
            }
            _ => {}
        }
        operands.clear();
    }
}

/// Sets the fill space and its colour.
fn set(state: &mut State, space: &str, operands: &[String]) {
    space.clone_into(&mut state.space);
    state.colour = operands.to_vec();
}

fn note(seen: &mut Seen, kind: &str, state: &State, rendering: String) {
    let count = seen
        .entry((
            kind.to_owned(),
            state.space.clone(),
            state.colour.join(" "),
            rendering,
        ))
        .or_default();
    *count = count.saturating_add(1);
}

/// Walks the form `XObject` `name` names in `resources`, under its own resources where it states
/// them (§8.10.1), from the state its `Do` found.
fn form(
    document: &Document,
    resources: &Dictionary,
    name: &[u8],
    state: &State,
    seen: &mut Seen,
    depth: usize,
) {
    let objects = document.get_key(resources, "XObject");
    let Some(stated) = objects
        .as_dict()
        .and_then(|objects| objects.get(&String::from_utf8_lossy(name)).cloned())
    else {
        return;
    };
    let resolved = document.resolve(&stated);
    let Some(stream) = resolved.as_stream() else {
        return;
    };
    if stream
        .dict
        .get("Subtype")
        .and_then(Object::as_name)
        .map(pdf_syntax::Name::as_bytes)
        != Some(b"Form".as_slice())
    {
        return;
    }
    let own = document
        .get_key(&stream.dict, "Resources")
        .as_dict()
        .cloned()
        .unwrap_or_else(|| resources.clone());
    let content = decoded(document, stream);
    walk(
        document,
        &content,
        &own,
        state.clone(),
        seen,
        depth.saturating_add(1),
    );
}
