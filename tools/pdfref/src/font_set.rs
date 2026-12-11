//! What a reference renderer could substitute for a font a document names and does not embed.
//!
//! # Why the cache key needs it
//!
//! A page that names a font it does not embed is drawn with whatever the renderer finds on this
//! machine (ISO 32000-2 §9.5 NOTE 5 puts the result down to "the availability of fonts in the PDF
//! processor's environment"). `poppler` asks fontconfig for that face, so installing a font
//! package can change `pdftoppm`'s raster with no byte of `pdftoppm` changing — which is the
//! one class of stale render [`crate::cache`]'s key could not see (ADR 6581 §3: `fonts-liberation`
//! moved five pages under a warm cache). This module names the font set as one digest, and the
//! key reads it, so a changed font set is a changed key and the old entries become unreachable
//! rather than wrong (ADR 6661).
//!
//! # What is read, and why not the font files' bytes
//!
//! Two lists, both taken from fontconfig itself rather than from a directory this crate guesses:
//!
//! - **`fc-list`'s font files**, each by path, length and modification time. Their contents were
//!   measured as the alternative: 138 files, 130 MB, about 0.7 s to read on a warm page cache
//!   against about 0.06 s for the listing and its metadata. A package install or removal adds,
//!   removes or rewrites files, and each of those moves a path, a length or a time; a font whose
//!   bytes change with its length and time preserved is not something a package manager does.
//! - **`fc-conflist`'s configuration files**, by their listed line (which says whether each is
//!   in force) and their **contents**, because the substitution itself — which installed face
//!   answers `Arial` — is decided there, and they are small (about seventy files).
//!
//! Both are run with the environment the renderers inherit, so a `FONTCONFIG_FILE` that changes
//! what a renderer sees changes the digest too.
//!
//! Every reference's key reads it, not only `poppler`'s. Which programs consult fontconfig is a
//! fact about their builds this crate would have to keep current by hand, and a key that relies
//! on a remembered list is the failure the command-line half of the key exists to avoid; the
//! price is that a font install re-renders `mupdf`, `gs` and `hayro` too, once.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::digest::Sha256;

/// Changed whenever what the digest reads changes, so a digest of one shape is never compared
/// with a digest of another.
const SHAPE: &str = "pdfref-font-set-1";

/// The digest of this machine's font set as fontconfig resolves it, or `None` when fontconfig's
/// tools could not be run.
///
/// `None` makes [`crate::cache::Cache`] store and answer nothing: a key that cannot see the font
/// set is the stale-render risk this module exists to remove, and an uncached run is merely
/// slower.
#[must_use]
pub fn of_this_machine() -> Option<String> {
    let fonts = listed(Command::new("fc-list").arg("--format").arg("%{file}\n"))?;
    let configuration = listed(&mut Command::new("fc-conflist"))?;
    let fonts: Vec<PathBuf> = fonts.into_iter().map(PathBuf::from).collect();
    Some(digest(&fonts, &configuration))
}

/// The digest of a font set: every font file by path, length and modification time, and every
/// configuration line with the contents of the file it names.
///
/// Order-independent in both lists: fontconfig promises no order, and two listings of one set
/// must give one digest. A file that cannot be read is folded in as unreadable rather than
/// skipped, so that it becoming readable is a change.
#[must_use]
pub fn digest(fonts: &[PathBuf], configuration: &[String]) -> String {
    let mut fonts: Vec<&PathBuf> = fonts.iter().collect();
    fonts.sort();
    fonts.dedup();
    let mut configuration: Vec<&String> = configuration.iter().collect();
    configuration.sort();
    configuration.dedup();

    let mut key = Sha256::new();
    key.update_field(SHAPE.as_bytes());
    key.update_field(&(fonts.len() as u64).to_be_bytes());
    for font in fonts {
        key.update_field(font.as_os_str().as_encoded_bytes());
        key.update_field(&stamp(font));
    }
    key.update_field(&(configuration.len() as u64).to_be_bytes());
    for line in configuration {
        key.update_field(line.as_bytes());
        match configured_file(line).map(std::fs::read) {
            Some(Ok(contents)) => key.update_field(&contents),
            Some(Err(_)) => key.update_field(b"unreadable"),
            None => key.update_field(b"no file"),
        }
    }
    key.hex()
}

/// A font file's length and modification time in nanoseconds, or a marker when it has none.
fn stamp(font: &Path) -> Vec<u8> {
    let Ok(metadata) = std::fs::metadata(font) else {
        return b"unreadable".to_vec();
    };
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    let mut stamp = metadata.len().to_be_bytes().to_vec();
    stamp.extend_from_slice(&modified.to_be_bytes());
    stamp
}

/// The configuration file an `fc-conflist` line names: `+ /etc/fonts/conf.d/x.conf: description`,
/// the sign saying whether it is in force.
fn configured_file(line: &str) -> Option<PathBuf> {
    let rest = line.get(2..)?;
    let path = rest.split_once(": ").map_or(rest, |(path, _)| path);
    Some(PathBuf::from(path))
}

/// The lines a fontconfig tool printed, or `None` if it could not be run or failed.
fn listed(command: &mut Command) -> Option<Vec<String>> {
    let output = command.output().ok()?;
    if !output.status.success() {
        return None;
    }
    Some(
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| !line.is_empty())
            .map(ToOwned::to_owned)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{configured_file, digest};

    /// A private directory of files standing in for fonts and a configuration file.
    fn scratch(name: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("pdfref-font-set-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory).expect("a temporary directory can be created");
        directory
    }

    #[test]
    fn two_font_sets_give_two_digests_and_one_set_gives_one() {
        let directory = scratch("sets");
        let nimbus = directory.join("NimbusSans-Regular.otf");
        let liberation = directory.join("LiberationSans-Regular.ttf");
        std::fs::write(&nimbus, b"a font").expect("written");
        std::fs::write(&liberation, b"another font").expect("written");
        let configuration = directory.join("30-metric-aliases.conf");
        std::fs::write(&configuration, b"<fontconfig/>").expect("written");
        let lines = vec![format!("+ {}: Metric aliases", configuration.display())];

        let before = digest(std::slice::from_ref(&nimbus), &lines);
        let after = digest(&[nimbus.clone(), liberation.clone()], &lines);
        assert_ne!(before, after, "a font installed is a different set");
        assert_eq!(
            after,
            digest(
                &[liberation.clone(), nimbus.clone(), nimbus.clone()],
                &lines
            ),
            "one set listed in another order, or twice, is one set"
        );
        assert_eq!(before, digest(std::slice::from_ref(&nimbus), &lines));

        std::fs::write(&liberation, b"another font, rewritten").expect("written");
        assert_ne!(
            after,
            digest(&[nimbus.clone(), liberation.clone()], &lines),
            "a font file rewritten is a different set"
        );

        std::fs::write(&configuration, b"<fontconfig><alias/></fontconfig>").expect("written");
        assert_ne!(
            before,
            digest(std::slice::from_ref(&nimbus), &lines),
            "a substitution rule changed is a different set"
        );
        let disabled = vec![format!("- {}: Metric aliases", configuration.display())];
        assert_ne!(
            digest(std::slice::from_ref(&nimbus), &lines),
            digest(std::slice::from_ref(&nimbus), &disabled),
            "a rule taken out of force is a different set"
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_configuration_line_names_its_file() {
        assert_eq!(
            configured_file("+ /etc/fonts/conf.d/10-hinting-slight.conf: Set hintslight"),
            Some(PathBuf::from("/etc/fonts/conf.d/10-hinting-slight.conf"))
        );
        assert_eq!(
            configured_file("- /etc/fonts/conf.d/70-no-bitmaps.conf"),
            Some(PathBuf::from("/etc/fonts/conf.d/70-no-bitmaps.conf"))
        );
    }
}
