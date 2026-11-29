# 2378 — Attachments and portable collections, audited

Round 2378 was read-only and ran on main at `0554e750a`; it worked in the worktree
`pdf-viewer-audit4`. It reads the path an embedded file travels: from the document, through the
viewer, to the reader's disk or to a tab of its own. It compares that path with ISO 32000-2 §7.11
(file specifications, embedded file streams, `/EF`, `/RF`, `/UF`), §14.13 (`/AFRelationship`),
§12.3.5 (collections: schema, sort, folders, `/D`, `/View`), §12.5.6.15 (file attachment
annotations) and §12.6.4.4 (GoToE). The findings are in
[`2378-attachments-and-collections-audit/findings.json`](2378-attachments-and-collections-audit/findings.json),
in 2038's schema. There are 12: 3 high, 4 medium and 5 low. Nothing was fixed, and no `cargo`
command ran.

## Method

- **The code was read on the path itself.** The path has five stops:
  - `pdf-model`'s `attachment`, `file_spec`, `collection` and the GoToE reader in `action`;
  - `viewer-core`'s `hand_over`, `exhibit`, `Viewer::extract` and `interact::initial_document`;
  - `viewer-host`'s `requests::extracted`, the `NativeWindow` default `write_extracted` and
    `write_saved`, `policy::may_open_extracted` and `Named::embedded`;
  - `viewer-ui`'s own `write_extracted`;
  - the WinUI host's extract call.

  `grep -rn 'fn write_extracted'` shows that gtk, qt and the FFI window use the default.
- **The clause text was read in `doc/md/`.** That covers Table 153's `/D`, Table 205's `/R` and
  `/N`, §7.11.4.2 and §12.5.6.15's "opportunity".
- **One Sonnet subagent listed earlier findings** in every `doc/reviews/*/findings.json`. These
  were not filed again: 2038-B05/B06/B23/B36/B74/B76/D01/D02, 2131-B06 (fixed), 2282-B02,
  2315-E07, 2316-R07 (no restriction level on a window's save), 2324-D07/D12, 2334-P06/P07,
  2335-J03/J12 and 2367-E03/E07. None of them is about where a save lands or what it is called.

## What holds

| question | verdict |
|---|---|
| `/UF` over `/F` | Holds. `FileSpec::display_name` takes `/UF`, then `/F` as a text string. `/EF`'s stream is taken from `/UF` first, then `/F` and the platform keys. |
| `/CheckSum` | Holds. It is compared over the *decoded* bytes as Table 45 says, and a mismatch is said, not acted on (`hand_over`, `quorra-transform attachments`). |
| `/AFRelationship` | Holds. All eight of Table 43's values are read, and others are kept as `Other`. |
| the four extraction routes | Hold for reach: the name tree, the catalog's and DParts' `/AF`, a page's `/AF` and rich-media assets, and an annotation's `/FS` and `/AF`. |
| a URI's `ef` | Holds. A fragment-named PDF opens only under the reader's `embedded_documents` level (`ask` asks). A fragment-named non-PDF is never written (`may_write_extracted`). A person's extraction of a PDF writes it and never opens it. |
| the save runs nothing | Holds. No attachment is handed to the system opener. Only clause 13's media goes to a player, through `policy/media.rs`'s private directory and its `begins_as_a_program` check. |
| decoding is confined | Holds. `hand_over` runs in the renderer, and only bytes and a name cross to the host. |
| collection `/D` | Holds as Table 153 states it: a missing `/D` means the container, an unmatched one the first file in display order, and no files means empty. |
| folders | Hold. `/Child` and `/Next` are followed with a visited set, a depth bound and a budget. Keys with a `<ID>` prefix are split by `folder_of`. §12.3.5.2's name restrictions are reported. |

## Findings, in fix-group order

**G1 — the save lands where it says** (A01, A02, A03, A04, A12). This is the group the brief ranks
first. A file a document names is written beside the document by `std::fs::write`, which
overwrites what is already there and follows a symbolic link. The write runs after any click on an
annotation that carries `/AF`. The name is cleaned three different ways in three places, and one
of them falls back to the raw string. Nothing handles device names, NTFS streams, dotfiles or
executable extensions. One host-neutral writer fixes all five: `create_new`, the next free name,
one sanitiser shared with `pattern::sanitise`, and `parent() == directory` asserted. The
documents that suffer are ordinary ones: two ZUGFeRD invoices in one folder both carry
`factur-x.xml`.

**G2 — the right file** (A05, A06). A GoToE chain that holds an unknown `/R`, lacks one, or runs
past 32 levels is cut short and lands in an intermediate document. This is the result the `/R /C`
arm refuses by name. Files are found by their display string: GoToE's `/N`, the collection's `/D`
and every panel row's Extract all take the first equal name. So an `/AF` file can stand in for a
tree entry, and the second of two files that share a name cannot be saved.

**G3 — what the bytes are** (A07, A08, A09, A10). A truncated or corrupt decode is saved as whole.
`pdf-transform` reports the same damage. Every decode refusal is called an unknown filter, a size
mismatch is not said, and `/RF`'s related files are left behind without a word.

**G4 — collections** (A11). Wrong-typed entries are removed from `/Sort`'s `/S` and `/A` before
the two arrays are paired by position.

## Not read

The XFA attachment route (2038-T112). `pdf-transform`'s `attachments --attach` writer and the
archive conversion's attachment remedies. The Qt and GTK panels beyond the shared `panel.rs` rows.
The navigator layouts' own rendering.

## A question

`doc/questions/Q1342-should-saving-an-attachment-ask-where.md` asks the owner whether a save
offers a location (a save dialog) or stays "beside the document" with a fresh name. G1 is correct
either way, and it does not wait for the answer.
