# 4444 — The confined window converts, through a second worker

Session 2522. Status: **accepted**, built. Context: `doc/questions/A1751` ("enabling it in the
confined window too"); ADR 1954 decision 7, which this replaces; ADRs 0713 (the confined window),
4441 to 4443; `CLAUDE.md` principle 3.

## Decision

- **`Command::Archive` crosses `viewer-confined`'s pipe** (command kind 65: the target as the word
  `--archive` names it, and the profile's name), so the worker that holds the document asks
  Table 22's bit 11 at the reader's level, as every other window's core does.
- **Its grant crosses back without the bytes** (event kind 35: document, target, profile). The
  decoded `Event::Archiving` holds an empty `FileBytes`; the window converts the file it holds
  itself, by its own path — the file it already opens to hand the worker — through the same
  `Converter` as every window, so the conversion runs in `quorra-transform-worker`.
- **Neither process on this window's pipe converts.** The window opens a file and passes it on, as
  it did; the renderer's system-call set and its worker program are unchanged.
- **Shift+A** asks for the conversion `--archive` chose; with none chosen the window says to start
  it with `--archive`, because it draws no chooser. **Shift+Escape** stops a running one.
- **A missing worker converts nothing here**: the in-process yes of ADR 4443 would make this
  window's process parse the document, which is the one thing it exists not to do.
- The password a document opened with is not handed to the conversion: this window sends it into
  the confinement inside `Command::Open` and keeps no copy, so an encrypted document with a user
  password is refused by the worker in its own words. Owed.
