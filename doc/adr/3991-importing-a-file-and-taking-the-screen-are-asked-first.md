# 3991 — Importing a file and taking the screen are asked first

Session 2356. Status: **accepted**. Context: `doc/questions/A1157` (Q1157 option 1, the owner,
2026-11-28); review 2316 findings R06, R08 and R09; `CLAUDE.md` principle 3; ISO 32000-2 §12.7.6.4,
§7.7.2 Table 29.

## The decision

Two acts a document performs on the reader's machine without a question get `CLAUDE.md`'s four
levels on the menu's machine group, `ask` by default:

- **§12.7.6.4's import of a file beside the document** — `--import-data=refuse|ask|warn|read`,
  `Act::ImportingData`, `QUORRA_POLICY_IMPORT_DATA`. The level decides whether the act happens;
  which file it may reach is still `read_import`'s one rule at every level (a relative path in or
  below the document's directory), so `read` widens nothing.
- **Table 29's `/PageMode /FullScreen`** — `--full-screen=refuse|ask|warn|enter`,
  `Act::EnteringFullScreen`, `QUORRA_POLICY_FULL_SCREEN`. At `refuse` and `ask` the document opens
  in the window (`Presenting::hold` keeps §12.2's `/NonFullScreenPageMode`, so a `yes` enters the
  same full screen the catalog asked for and leaving it goes where the document said). `p` and
  Escape are the reader's at every level.

The decision is `viewer_host::policy::importing` and `entering_full_screen`, asked once; the native
windows carry it out in `native_window` and `quorra` in `dispatch.rs` and `app.rs`. A `warn` or
`refuse` sentence is said through `NativeWindow::tell`, so in full screen it brings the status line
back (ADR 3981). `quorra-confined` keeps refusing an import at every level: it has no filesystem.

**What stays refused at every level, and why.** A launch action naming a program (ADR 1358) and a
link whose scheme is not `http`, `https` or `mailto` (ADR 1155) are the sandbox's boundary, which
principle 3 says is not negotiable; a level would make it negotiable. A script's `this.print()`
stays excluded under `doc/questions/A193`'s Tier 2, and the surface's reason now says that rather
than pointing at RFC 0004, whose printing exists.

## Cost

Two more rows on every window's menu and two more settings words. A document that asks for full
screen now opens with a question in front of it by default, which is the owner's choice of default.
