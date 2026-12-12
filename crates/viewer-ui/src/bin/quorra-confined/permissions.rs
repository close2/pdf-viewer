//! The machine-side policies — a launched document and a media clip handed to this machine's own
//! program, a link's address handed to its opener, and a file a document names opened beside it —
//! adjustable without a round trip to the worker.

use viewer_host::{Act, ActLevel, Restrictions};
use winit::keyboard::{Key, NamedKey};

use super::Host;

impl Host {
    fn permissions_rows(&self) -> Vec<viewer_host::Row> {
        let standing = Restrictions::new(viewer_core::RestrictionPolicy::default())
            .with(ActLevel::LaunchedDocuments(self.launched_documents))
            .with(ActLevel::MediaFiles(self.media_files))
            .with(ActLevel::Links(self.links))
            .with(ActLevel::RemoteDocuments(self.remote_documents));
        let mut rows = standing.act_rows(Act::LaunchedDocuments);
        rows.extend(standing.act_rows(Act::HandingMedia));
        rows.extend(standing.act_rows(Act::OpeningLinks));
        rows.extend(standing.act_rows(Act::OpeningRemote));
        rows
    }

    /// Modal cards and text entry keep their keys; a menu choice never waits on the worker.
    pub(super) fn permissions_key(&mut self, key: &Key) -> bool {
        if self.password.shown || self.question.shown || self.typing.is_some() {
            return false;
        }
        if matches!(key.as_ref(), Key::Character("r" | "R")) {
            self.permissions.toggle(self.permissions_rows());
        } else if self.permissions.shown {
            match key {
                Key::Named(NamedKey::Escape) => self.permissions.hide(),
                Key::Named(NamedKey::ArrowDown) => {
                    self.permissions.move_by(1);
                }
                Key::Named(NamedKey::ArrowUp) => {
                    self.permissions.move_by(-1);
                }
                Key::Named(NamedKey::Enter) => self.permissions_choose(),
                _ => {}
            }
        } else {
            return false;
        }
        self.redraw();
        true
    }

    fn permissions_choose(&mut self) {
        let Some(chosen) = self.permissions.act_level() else {
            return;
        };
        match chosen {
            ActLevel::LaunchedDocuments(level) => self.launched_documents = level,
            ActLevel::MediaFiles(level) => self.media_files = level,
            ActLevel::Links(level) => self.links = level,
            ActLevel::RemoteDocuments(level) => self.remote_documents = level,
            // The four acts this menu offers are the four this window performs itself.
            ActLevel::Submissions(_)
            | ActLevel::EmbeddedDocuments(_)
            | ActLevel::Scripts(_)
            | ActLevel::ImportedData(_)
            | ActLevel::FullScreen(_)
            | ActLevel::PrintLosses(_) => {
                return;
            }
        }
        eprintln!("{}", viewer_host::act_chosen(chosen));
        self.permissions.refill(self.permissions_rows());
    }

    pub(super) fn permissions_pointer(&mut self) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let extent = window.inner_size();
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a display's scale is a small ratio"
        )]
        let scale = window.scale_factor() as f32;
        if self
            .permissions
            .press(self.cursor, extent.width, extent.height, scale)
        {
            self.permissions_choose();
            self.redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{path::PathBuf, time::Instant};

    #[test]
    fn launch_menu_changes_the_policy_without_a_worker() {
        let mut host = Host::new(
            PathBuf::from("unopened.pdf"),
            0,
            true,
            false,
            Instant::now(),
        );
        assert!(host.permissions_key(&Key::Character("r".into())));
        assert!(host.permissions.shown);
        for level in viewer_host::LaunchedDocuments::ALL {
            assert!(host.permissions_key(&Key::Named(NamedKey::Enter)));
            assert_eq!(host.launched_documents, level);
            host.permissions_key(&Key::Named(NamedKey::ArrowDown));
        }
        // The media level's four follow the launch's, `ask` standing until one is chosen
        // (ADR 3201).
        assert_eq!(host.media_files, viewer_host::MediaFiles::Ask);
        for level in viewer_host::MediaFiles::ALL {
            assert!(host.permissions_key(&Key::Named(NamedKey::Enter)));
            assert_eq!(host.media_files, level);
            host.permissions_key(&Key::Named(NamedKey::ArrowDown));
        }
        // A link's four and a file beside's four follow, each `ask` until one is chosen, so a
        // window started with no command line can still refuse either (ADR 6693).
        assert_eq!(host.links, viewer_host::Links::Ask);
        for level in viewer_host::Links::ALL {
            assert!(host.permissions_key(&Key::Named(NamedKey::Enter)));
            assert_eq!(host.links, level);
            host.permissions_key(&Key::Named(NamedKey::ArrowDown));
        }
        assert_eq!(host.remote_documents, viewer_host::RemoteDocuments::Ask);
        for level in viewer_host::RemoteDocuments::ALL {
            assert!(host.permissions_key(&Key::Named(NamedKey::Enter)));
            assert_eq!(host.remote_documents, level);
            host.permissions_key(&Key::Named(NamedKey::ArrowDown));
        }
        assert_eq!(
            host.launched_documents,
            viewer_host::LaunchedDocuments::Open,
            "choosing a media level leaves the launch's"
        );
        assert_eq!(host.media_files, viewer_host::MediaFiles::Open);
        host.permissions_key(&Key::Named(NamedKey::Escape));
        assert!(!host.permissions.shown);
    }
}
