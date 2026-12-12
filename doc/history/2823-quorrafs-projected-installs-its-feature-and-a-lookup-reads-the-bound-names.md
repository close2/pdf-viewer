# 2823 — `quorrafs-projected` installs its feature, and a lookup reads the bound names

2026-12-12, `pdf-viewer-lane7`, branch `round-2823` (ea9c2f7de). A2160 built (ADR 6790);
`doc/todo/35` item 1's case remainder (ADR 6789).

- **`--install`** (`pdf-projfs/src/install.rs`): a Windows whose ProjFS library loads is told
  "on already" and asked nothing (0); else a process without an elevated token
  (`windows_sandbox::token_is_elevated`, new) is refused by name with both ways to take the step
  (3); else `%SystemRoot%\System32\dism.exe /Online /English /Enable-Feature
  /FeatureName:Client-ProjFS /NoRestart` decides: 0 on, 3010 or a library still unloaded is 4
  (restart), 740 is 3, anything else 7 with its words; 2 off Windows. The first run's refusal
  adds `quorrafs-projected --install` to `windows-projection`'s sentence; the start's stale "not
  done" sentence is gone (every section 5.2 write is made since ADR 6781).
- **Shipped**: the Windows snapshot's matrix gains `quorrafs-projected` and `pdf-vfs-worker` (its
  comment that `pdf-vfs` does not build on Windows dropped), a MANIFEST line and a README
  paragraph; CI's ProjFS step runs `--install` and still reads the state back.
- **Case lookup** (tests first, both failing): `Vfs::names` of `pages/` under a binding names the
  binding's names — no tombstone, bound names past the pages held — so `PAGES\0006.PDF` after a
  deletion reads the sixth page. `pdf-vfs` `the_names_a_lookup_reads_are_the_bound_names`,
  `pdf-projfs` `a_name_in_another_case_past_the_pages_held_reads_its_page`.
- **Notebook** (MSVC, round 2822's worktree, this round's `crates/` files copied in; feature
  on, session elevated, left on): `--install` answered "on already", status 0, elevated and under `runas /trustlevel:0x20000`
  (which keeps the High label, so a non-elevated token was not reached); usage status 2.
  `pdf-vfs` `a_identity` 10 of 11: `two_mounts_committing_at_once_lose_no_edit` fails 3 of 3
  with this round's `pdf-vfs` files reverted as well: older than this round, on `doc/todo/35`.
- **Teaching**: `doc/crate-map.md`'s two rows changed; three whole-walk stages re-read, stamped.

No owner audit file edited; `expected-failures-current.json` unchanged (empty). Ledger: no clause touched.

**Gates.** `final.sh` over `pdf-vfs pdf-vfs-ffi pdf-fuse pdf-projfs windows-projection
windows-sandbox`, `pdf-vfs`'s worker in bins, fuzz on: fmt, clippy, bins, windows 0; nextest 0
(197 passed, 2 skipped; audit-diff failed 0, expected 0); doc, fuzz 0; conf 100 on this
paragraph's placeholder alone, then rerun on it alone: exit 0. Notebook stage on the final
source, workers rebuilt first: `pdf-projfs` 30 of 30, exit 0.

**Left, in order.** (1) `a_identity`'s two-mount commit losing an edit on Windows. (2) A refused
replacement's file shadowing the page until `clear` (ADR 6781's cost). (3) `--install` on a
Windows with the feature off and from a non-elevated token, seen by a person.

Trap: `runas /trustlevel:0x20000` from an elevated session keeps the High mandatory label.
