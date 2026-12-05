//! Bytes shared with the buffer they were read from: what a stream's data is (ADR 4593).
//!
//! ISO 32000-2 §7.3.8.1 places a stream's data in the file, "between the end-of-line marker
//! following the stream keyword and the endstream keyword", and §7.3.8.2's `/Length` says "how
//! many bytes of the PDF file are used for the stream's data". The data *is* a range of the file,
//! so a reader that holds the file can hold the data as that range and nothing more. A copy per
//! stream costs nothing on a valid file, whose streams are disjoint, and costs a file's length per
//! stream on a hostile one: a cross-reference table may place k objects at headers inside one
//! payload with no `endstream`, so that each extent runs to the end of the file (review 2490's
//! N12). A view of the file holds the bytes once and k handles.
//!
//! The same type carries the bytes a reader made rather than found — decrypted data, a decoded
//! object stream, a caller's own `Vec` — taken as they are given, so that a stream's data has one
//! type whichever way it arrived.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, Range};
use std::sync::Arc;

/// An immutable range of bytes, shared with the buffer it is a range of.
///
/// Cloning is a reference count and two integers; [`Self::slice`] is a narrower view of the same
/// buffer. Dereferences to `[u8]`, and compares, hashes and prints as the bytes it views, so that
/// a reader sees no difference between a view and a copy except what it holds.
#[derive(Clone)]
pub struct SharedBytes {
    /// The buffer the view is a range of.
    source: Source,
    /// Where the view begins in [`Self::source`].
    start: usize,
    /// Where the view ends in [`Self::source`]; never before `start` nor past the buffer's end.
    end: usize,
}

/// The buffer behind a [`SharedBytes`], in whichever of the two shapes it arrived.
///
/// Both are kept as given because turning one into the other copies it: `Arc<[u8]>: From<Vec<u8>>`
/// needs room for a header the `Vec` does not have (ADR 0795), which is why the file itself is held
/// as an `Arc<Vec<u8>>` where a host gave a `Vec`.
#[derive(Clone)]
enum Source {
    /// A vector taken as it was given.
    Vector(Arc<Vec<u8>>),
    /// A slice that was already reference-counted.
    Slice(Arc<[u8]>),
}

impl Source {
    /// The whole buffer.
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Vector(bytes) => bytes,
            Self::Slice(bytes) => bytes,
        }
    }
}

impl SharedBytes {
    /// A view of `range` of `bytes`, clipped to its end as a slice's `get` would clip it.
    pub(crate) fn of_vector(bytes: Arc<Vec<u8>>, range: Range<usize>) -> Self {
        Self::clipped(Source::Vector(bytes), range)
    }

    /// A view of `range` of `bytes`, clipped to its end as a slice's `get` would clip it.
    pub(crate) fn of_slice(bytes: Arc<[u8]>, range: Range<usize>) -> Self {
        Self::clipped(Source::Slice(bytes), range)
    }

    /// `range` of `source`, with an end past the buffer's taken as its end and a start past the
    /// end as an empty view there.
    fn clipped(source: Source, range: Range<usize>) -> Self {
        let length = source.bytes().len();
        let end = range.end.min(length);
        let start = range.start.min(end);
        Self { source, start, end }
    }

    /// The view of `range` of these bytes — the same buffer, held once — with an end past the
    /// view taken as its end and a start past the end as an empty view there, as a slice's `get`
    /// would clip it.
    #[must_use]
    pub fn slice(&self, range: Range<usize>) -> Self {
        let end = self.start.saturating_add(range.end).min(self.end);
        let start = self.start.saturating_add(range.start).min(end);
        Self {
            source: self.source.clone(),
            start,
            end,
        }
    }

    /// The view of what `inner` is of these bytes, where `inner` is a subslice of them — the same
    /// memory, not merely equal bytes — and `None` where it is not.
    ///
    /// For a reader handed both a buffer and a slice of it by code that knows only slices: the
    /// parser is given its input as a slice, and makes a stream's data a view through this.
    #[must_use]
    pub(crate) fn view_of(&self, inner: &[u8]) -> Option<Self> {
        let outer = self.as_ref();
        let outer_at = outer.as_ptr().addr();
        let inner_at = inner.as_ptr().addr();
        let offset = inner_at.checked_sub(outer_at)?;
        let end = offset.checked_add(inner.len())?;
        (end <= outer.len()).then(|| self.slice(offset..end))
    }

    /// Whether `self` and `other` view the same buffer, whatever their ranges.
    #[must_use]
    pub fn shares_buffer_with(&self, other: &Self) -> bool {
        match (&self.source, &other.source) {
            (Source::Vector(one), Source::Vector(two)) => Arc::ptr_eq(one, two),
            (Source::Slice(one), Source::Slice(two)) => Arc::ptr_eq(one, two),
            _ => false,
        }
    }

    /// These bytes as an `Arc<[u8]>`: the buffer itself where this view is the whole of a shared
    /// slice, and a copy of the range otherwise.
    ///
    /// For the readers whose answer is an `Arc<[u8]>` — a decode with no filter to run is the
    /// one that matters — so that a stream's data is copied where such a reader asks for it, once
    /// per asking, rather than once per stream at parse.
    #[must_use]
    pub fn to_arc(&self) -> Arc<[u8]> {
        // not a repair: a view that is not a whole slice is copied, the same bytes either way.
        self.whole_slice().unwrap_or_else(|| Arc::from(&**self))
    }

    /// The shared slice itself, where this view is the whole of one; `None` where handing the
    /// bytes out as an `Arc<[u8]>` would copy them.
    #[must_use]
    pub fn whole_slice(&self) -> Option<Arc<[u8]>> {
        match &self.source {
            Source::Slice(bytes) if self.start == 0 && self.end == bytes.len() => {
                Some(Arc::clone(bytes))
            }
            _ => None,
        }
    }

    /// How many bytes the buffer behind this view holds — what keeping the view keeps alive.
    #[must_use]
    pub fn buffer_len(&self) -> usize {
        self.source.bytes().len()
    }
}

impl Deref for SharedBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // not a repair: `start <= end <= len` is kept by every constructor, so the default is
        // never taken; it stands where an index would panic.
        self.source
            .bytes()
            .get(self.start..self.end)
            .unwrap_or_default()
    }
}

impl AsRef<[u8]> for SharedBytes {
    fn as_ref(&self) -> &[u8] {
        self
    }
}

impl Default for SharedBytes {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}

impl fmt::Debug for SharedBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

impl PartialEq for SharedBytes {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl Eq for SharedBytes {}

impl PartialEq<[u8]> for SharedBytes {
    fn eq(&self, other: &[u8]) -> bool {
        **self == *other
    }
}

impl Hash for SharedBytes {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (**self).hash(state);
    }
}

impl From<Vec<u8>> for SharedBytes {
    /// Takes the vector as it is: no copy.
    fn from(bytes: Vec<u8>) -> Self {
        let end = bytes.len();
        Self {
            source: Source::Vector(Arc::new(bytes)),
            start: 0,
            end,
        }
    }
}

impl From<Arc<[u8]>> for SharedBytes {
    /// Shares the slice: no copy.
    fn from(bytes: Arc<[u8]>) -> Self {
        let end = bytes.len();
        Self {
            source: Source::Slice(bytes),
            start: 0,
            end,
        }
    }
}

impl From<Box<[u8]>> for SharedBytes {
    /// Takes the box as a vector: no copy.
    fn from(bytes: Box<[u8]>) -> Self {
        Self::from(bytes.into_vec())
    }
}

impl From<&[u8]> for SharedBytes {
    /// Copies the borrowed bytes, which nothing else owns, into a shared slice: one copy either
    /// way, and [`Self::to_arc`] then hands them out without another.
    fn from(bytes: &[u8]) -> Self {
        Self::from(Arc::<[u8]>::from(bytes))
    }
}

impl From<&Vec<u8>> for SharedBytes {
    /// Copies the borrowed vector, which its owner keeps, as [`From<&[u8]>`] does.
    fn from(bytes: &Vec<u8>) -> Self {
        Self::from(bytes.as_slice())
    }
}

impl<const N: usize> From<[u8; N]> for SharedBytes {
    fn from(bytes: [u8; N]) -> Self {
        Self::from(bytes.as_slice())
    }
}

impl<const N: usize> From<&[u8; N]> for SharedBytes {
    fn from(bytes: &[u8; N]) -> Self {
        Self::from(bytes.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_is_its_range_and_shares_its_buffer() {
        let whole = SharedBytes::from(b"0123456789".to_vec());
        let middle = whole.slice(2..6);
        assert_eq!(&*middle, b"2345");
        assert!(middle.shares_buffer_with(&whole));
        assert_eq!(middle.buffer_len(), 10);
        assert_eq!(
            &*middle.slice(1..10),
            b"345",
            "a range past the view is clipped to it"
        );
        assert_eq!(
            &*whole.slice(12..20),
            b"",
            "a start past the end is an empty view"
        );
    }

    #[test]
    fn a_subslice_is_found_where_it_is_and_an_equal_copy_is_not() {
        let whole = SharedBytes::from(Arc::<[u8]>::from(&b"stream data"[..]));
        let found = whole.view_of(&whole[7..]).expect("a subslice of the view");
        assert_eq!(&*found, b"data");
        assert!(found.shares_buffer_with(&whole));
        assert!(
            whole.view_of(b"data").is_none(),
            "equal bytes elsewhere are no view"
        );
    }

    #[test]
    fn a_view_compares_and_prints_as_its_bytes() {
        let view = SharedBytes::from(b"abc".to_vec()).slice(1..3);
        assert_eq!(view, SharedBytes::from(&b"bc"[..]));
        assert_eq!(format!("{view:?}"), format!("{:?}", &b"bc"[..]));
    }
}
