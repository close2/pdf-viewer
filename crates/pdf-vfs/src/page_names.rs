//! What a name under `pages/` means between one listing and the next.
//!
//! RFC 0003 section 5.2 makes an ordinal a **position** — "the next listing renumbers" — and a
//! file manager deletes a selection one name at a time from one listing: `0002.pdf`, then
//! `0005.pdf`. Read as positions, the second name is what was page 6 by the time it arrives,
//! and selecting a whole directory deletes every other page (review 2395's F03). The owner's
//! answer A1404 is that **the names stay bound to the pages they named until the directory is
//! listed again, per mount**: a page this mount deleted leaves its name a tombstone that
//! answers `ENOENT`, the pages after it keep their names, and the next listing renumbers.
//! Insertion stays positional, as section 5.2 states it.
//!
//! **A name past the end is read in the listing's names too** (ADR 4240). A tombstone is one to a
//! create as to every other verb, the deleted last page's name included — read as a position it
//! would be one past the end, and an append its own name could not then read. The name after the
//! last one the binding holds is the append, and it answers to the page it appended; one further
//! out is no name.
//!
//! This is arithmetic on positions rather than a record of page objects, because the only edits
//! that move a page are this mount's own, and each says exactly where it moved them. An edit by
//! anybody else is a document this mount has not listed, so it ends the binding and the names
//! are its positions again — the state a listing would leave.

use std::sync::Arc;

use crate::error::VfsError;
use crate::inventory::width;
use crate::layout::Kind;
use crate::layout::{Generator, Route, Write};
use crate::{Current, DirEntry, Serving, Vfs, path};

/// What a create of a listed name means while the binding is in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Created {
    /// A name bound to a page: an insertion is positional (RFC 0003 section 5.2).
    Positional,
    /// The name after the last one the binding holds: an append, which that name then answers to.
    Appended,
    /// A tombstone, or a name past the one after the last: nothing.
    Nothing,
}

/// The pages a listing named, and where each is now.
#[derive(Debug, Clone)]
pub(crate) struct PageNames {
    /// The width the listing spelled its ordinals at.
    width: usize,
    /// For the page listed as `index + 1`, its position now counted from 1, or `None` where this
    /// mount has deleted it since.
    positions: Vec<Option<usize>>,
    /// [`Serving::foreign_edits`] when the listing was taken; a different count is a document
    /// the listing did not show.
    foreign_edits: u64,
}

impl PageNames {
    /// The names a listing of `current` shows: every page under its own position.
    fn listed(current: &Current, foreign_edits: u64) -> Self {
        Self {
            width: width(current),
            positions: (1..=current.pages).map(Some).collect(),
            foreign_edits,
        }
    }

    /// This mount deleted the page at `position`: its name is a tombstone, and every page after
    /// it is one position earlier under the name it had.
    fn deleted(&mut self, position: usize) {
        for slot in &mut self.positions {
            *slot = match *slot {
                Some(at) if at == position => None,
                Some(at) if at > position => Some(at.saturating_sub(1)),
                other => other,
            };
        }
    }

    /// This mount inserted `count` pages before `position` of a document of `pages`: every page
    /// from there on is `count` positions later under the name it had, and pages appended past
    /// the last take the names after the last the binding holds, one each, in order.
    fn inserted(&mut self, position: usize, count: usize, pages: usize) {
        if position > pages {
            self.positions
                .extend((0..count).map(|offset| Some(position.saturating_add(offset))));
            return;
        }
        for slot in self.positions.iter_mut().flatten() {
            if *slot >= position {
                *slot = slot.saturating_add(count);
            }
        }
    }

    /// What a create of the name listed as `listed` means (ADR 4240).
    fn created(&self, listed: usize) -> Created {
        match listed
            .checked_sub(1)
            .and_then(|index| self.positions.get(index))
        {
            Some(Some(_)) => Created::Positional,
            None if Some(listed) == self.positions.len().checked_add(1) => Created::Appended,
            // A tombstone, and a name no listing showed and no append took.
            Some(None) | None => Created::Nothing,
        }
    }

    /// The position the name listed as `listed` means now, where it means one.
    ///
    /// A page appended since the listing holds the name [`PageNames::inserted`] gave it, so a name
    /// the binding does not hold is nothing: a page never answers to two names.
    fn position(&self, listed: usize) -> Option<usize> {
        listed
            .checked_sub(1)
            .and_then(|index| self.positions.get(index))
            .copied()
            .flatten()
    }

    /// The names that answer to a page: every listed name but a tombstone, and the name of each
    /// page appended since, at the width the listing spelled them.
    fn bound(&self) -> Vec<DirEntry> {
        self.positions
            .iter()
            .zip(1_usize..)
            .filter(|(position, _)| position.is_some())
            .map(|(_, listed)| DirEntry {
                name: path::page_name(listed, self.width, "pdf"),
                kind: Kind::File,
            })
            .collect()
    }
}

impl Serving {
    /// The binding in force, where one is: `None` where the names are positions, which is what
    /// a listing leaves and what a foreign edit leaves.
    fn page_names_in_force(&self) -> Option<&PageNames> {
        self.page_names
            .as_ref()
            .filter(|names| names.foreign_edits == self.foreign_edits)
    }

    /// The binding to move under an edit of this mount's own to `current`: the one in force, or
    /// the one a listing of `current` would make.
    fn page_names_to_move(&mut self, current: &Current) -> &mut PageNames {
        let foreign_edits = self.foreign_edits;
        if self
            .page_names
            .as_ref()
            .is_none_or(|names| names.foreign_edits != foreign_edits)
        {
            self.page_names = None;
        }
        self.page_names
            .get_or_insert_with(|| PageNames::listed(current, foreign_edits))
    }

    /// The names under `pages/` that answer while a binding is in force, or `None` where the
    /// names are positions.
    pub(crate) fn bound_page_names(&self) -> Option<Vec<DirEntry>> {
        self.page_names_in_force().map(PageNames::bound)
    }

    /// `pages/` was listed: its names are the positions again.
    pub(crate) fn renumbered(&mut self) {
        self.page_names = None;
    }

    /// This mount deleted the page at `position` of `current`.
    pub(crate) fn page_deleted(&mut self, current: &Current, position: usize) {
        self.page_names_to_move(current).deleted(position);
    }

    /// This mount inserted `count` pages before `position` of `current`.
    pub(crate) fn pages_inserted(&mut self, current: &Current, position: usize, count: usize) {
        self.page_names_to_move(current)
            .inserted(position, count, current.pages);
    }
}

impl Vfs {
    /// The generation being served, and what `path` means in it.
    pub(crate) fn listed_now(&self, path: &str) -> Result<(Arc<Current>, String), VfsError> {
        let mut held = self.held();
        let current = self.current_in(&mut held)?;
        let listed = Self::as_listed(&held, &current, path)?;
        Ok((current, listed))
    }

    /// The path `path` means now: a name under `pages/` read through the binding, every other
    /// path itself.
    ///
    /// The answer is the positional path, at `current`'s own width, so everything downstream —
    /// validation, the cache's key, the worker's question — sees one spelling per page and never
    /// learns there was a binding. A tombstone, and a listed name spelled at a width the listing
    /// did not use, are [`VfsError::NoSuchPath`].
    pub(crate) fn as_listed(
        held: &Serving,
        current: &Current,
        path: &str,
    ) -> Result<String, VfsError> {
        let missing = || VfsError::NoSuchPath(path.to_owned());
        let Some(names) = held.page_names_in_force() else {
            return Ok(path.to_owned());
        };
        let Some((route, captures)) = path::resolve(path) else {
            return Ok(path.to_owned());
        };
        if route.generator != Generator::ExtractedPage {
            return Ok(path.to_owned());
        }
        let listed = captures.page.ok_or_else(missing)?;
        let spelled = path::page_name(listed, names.width, "pdf");
        if path::components(path).and_then(|parts| parts.last().copied()) != Some(spelled.as_str())
        {
            return Err(missing());
        }
        let position = names.position(listed).ok_or_else(missing)?;
        Ok(format!(
            "/pages/{}",
            path::page_name(position, width(current), "pdf")
        ))
    }

    /// The row `path` names for a **create**, and its captures: [`Vfs::locate_for_write`], with a
    /// page name read through the binding where one is in force (ADR 4240).
    ///
    /// A name bound to a page is positional, as RFC 0003 section 5.2 makes an insertion; the
    /// name after the last one the binding holds appends, at the position after the last page;
    /// a tombstone and a name further out are [`VfsError::NoSuchPath`], because A1404 makes a
    /// deleted name answer `ENOENT` to every verb and no listing showed the other.
    pub(crate) fn locate_for_create(
        held: &Serving,
        current: &Current,
        path: &str,
    ) -> Result<(&'static Route, path::Captures), VfsError> {
        let missing = || VfsError::NoSuchPath(path.to_owned());
        let bound = held.page_names_in_force().and_then(|names| {
            let (route, captures) = path::resolve(path)?;
            let listed = captures
                .page
                .filter(|_| route.write.on_write == Write::InsertPages)?;
            Some((names, route, captures, listed))
        });
        let Some((names, route, captures, listed)) = bound else {
            return Self::locate_for_write(current, path);
        };
        match names.created(listed) {
            Created::Positional => Self::locate_for_write(current, path),
            Created::Nothing => Err(missing()),
            Created::Appended => {
                let spelled = path::page_name(listed, names.width, "pdf");
                if path::components(path).and_then(|parts| parts.last().copied())
                    != Some(spelled.as_str())
                {
                    return Err(missing());
                }
                let captures = path::Captures {
                    page: Some(current.pages.saturating_add(1)),
                    ..captures
                };
                Ok((route, captures))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Created, PageNames};

    fn six() -> PageNames {
        PageNames {
            width: 4,
            positions: (1..=6).map(Some).collect(),
            foreign_edits: 0,
        }
    }

    #[test]
    fn two_deletions_from_one_listing_take_the_two_pages_it_showed() {
        let mut names = six();
        names.deleted(2);
        // `0005.pdf` is the fifth page the listing showed, now fourth.
        assert_eq!(names.position(5), Some(4));
        names.deleted(4);
        assert_eq!(
            names.positions,
            [Some(1), None, Some(2), Some(3), None, Some(4)]
        );
        assert_eq!(names.position(2), None, "a tombstone");
        assert_eq!(names.position(6), Some(4));
    }

    #[test]
    fn an_insertion_moves_the_incumbent_and_its_name_follows() {
        let mut names = six();
        names.inserted(3, 2, 6);
        assert_eq!(names.position(3), Some(5));
        assert_eq!(names.position(2), Some(2));
        // `0007.pdf` was never listed and position 7 is listed page 5's now.
        assert_eq!(names.position(7), None);
    }

    #[test]
    fn a_page_appended_after_the_listing_answers_to_its_position() {
        let mut names = six();
        names.inserted(7, 1, 6);
        assert_eq!(names.position(7), Some(7));
        assert_eq!(names.position(8), None);
    }

    #[test]
    fn a_name_past_the_end_is_read_in_the_listings_names() {
        let mut names = six();
        names.deleted(6);
        // The deleted last page's name is one past the five pages left, and a tombstone still.
        assert_eq!(names.created(6), Created::Nothing);
        assert_eq!(names.created(7), Created::Appended);
        assert_eq!(names.created(8), Created::Nothing);
        assert_eq!(names.created(0), Created::Nothing);
        assert_eq!(names.created(5), Created::Positional);
        names.inserted(6, 1, 5);
        assert_eq!(
            names.position(7),
            Some(6),
            "the appended page answers to its name"
        );
        assert_eq!(names.position(6), None);
        assert_eq!(names.created(8), Created::Appended);
    }
}
