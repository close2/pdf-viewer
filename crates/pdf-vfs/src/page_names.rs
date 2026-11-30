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
//! This is arithmetic on positions rather than a record of page objects, because the only edits
//! that move a page are this mount's own, and each says exactly where it moved them. An edit by
//! anybody else is a document this mount has not listed, so it ends the binding and the names
//! are its positions again — the state a listing would leave.

use std::sync::Arc;

use crate::error::VfsError;
use crate::inventory::width;
use crate::layout::Generator;
use crate::{Current, Serving, Vfs, path};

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

    /// This mount inserted `count` pages before `position`: every page from there on is `count`
    /// positions later under the name it had.
    fn inserted(&mut self, position: usize, count: usize) {
        for slot in self.positions.iter_mut().flatten() {
            if *slot >= position {
                *slot = slot.saturating_add(count);
            }
        }
    }

    /// The position the name listed as `listed` means now, where it means one.
    ///
    /// A name the listing did not show — a page appended since — is its position, unless that
    /// position already has a listed name: a page never answers to two names, so the page the
    /// incumbent's name follows is not reached by a second.
    fn position(&self, listed: usize, pages: usize) -> Option<usize> {
        match listed
            .checked_sub(1)
            .and_then(|index| self.positions.get(index))
        {
            Some(slot) => *slot,
            None => (listed <= pages && !self.positions.contains(&Some(listed))).then_some(listed),
        }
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
        self.page_names_to_move(current).inserted(position, count);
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
        let position = names.position(listed, current.pages).ok_or_else(missing)?;
        Ok(format!(
            "/pages/{}",
            path::page_name(position, width(current), "pdf")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::PageNames;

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
        assert_eq!(names.position(5, 5), Some(4));
        names.deleted(4);
        assert_eq!(
            names.positions,
            [Some(1), None, Some(2), Some(3), None, Some(4)]
        );
        assert_eq!(names.position(2, 4), None, "a tombstone");
        assert_eq!(names.position(6, 4), Some(4));
    }

    #[test]
    fn an_insertion_moves_the_incumbent_and_its_name_follows() {
        let mut names = six();
        names.inserted(3, 2);
        assert_eq!(names.position(3, 8), Some(5));
        assert_eq!(names.position(2, 8), Some(2));
        // `0007.pdf` was never listed and position 7 is listed page 5's now.
        assert_eq!(names.position(7, 8), None);
    }

    #[test]
    fn a_page_appended_after_the_listing_answers_to_its_position() {
        let mut names = six();
        names.inserted(7, 1);
        assert_eq!(names.position(7, 7), Some(7));
        assert_eq!(names.position(8, 7), None);
    }
}
