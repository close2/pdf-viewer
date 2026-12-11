# 2804 — One restriction grammar in every tool

2026-12-11, `pdf-viewer-lane6`, branch `round-2804` (bfd28daad). The audit lane: review 2316's R12 and
round 2801's left item 3, each re-verified first; R05 and review 2317's C07 and C08 not reached.

- **2316-R12** (ADR 6637), **premise held**: `quorra-transform`'s `policy` read one `Level` into a
  one-field `pdf_transform::Policy`, and `--restrictions=copy:on,assemble:off` exited 1 as not a level
  (the new test, failing first). `pdf_model::restriction` now holds `Operation::ALL`, `Operation::word`,
  `Operation::named` and `read_levels`, the one grammar; `viewer_host::restrictions` and the batch
  tool fold its pairs onto their own policy, and `RestrictionPolicy`'s three items delegate. The bare
  level is ADR 1144 §5's shorthand, kept; `extract` is refused by name, the word being `copy`.
  `pdf_transform::Policy` holds a level per operation (a field each, exhaustive `level` and `with`), a
  yes on the terminal lowers the asked operation only, and `pdf-vfs`'s open frame carries every
  operation's level. Tests: `verbs::restrictions_are_a_level_per_operation`; three
  `restriction::tests` in `pdf-model`; the open frame's round trip, now with a mixed policy.
- **Round 2801's left item 3**, premise held: `RestrictionPolicy`'s paragraph called `Print` and
  `Assemble` `pdf_transform`'s verbs. It now names `Command::Print` (GTK, Qt, the Windows print job),
  `Command::Archive` (every window) and the batch tool's own policy.
- Teaching: thirteen stages stamp the files changed (form 2 to 4 and whole walk, page 7, signature 3
  and 4, copy 5 and whole walk, PDF/A 1, 2, 5 and whole walk), each re-read whole; none rests on the
  grammar, `Policy`'s shape or the stale paragraph, so none changed, and each is stamped.

No owner audit file edited. Ledger: §7.6.4.1 stays `implemented`, its note naming `pdf_transform::Policy`
and `read_levels`. `expected-failures-current.json` unchanged, its list empty.

**Gates.** `final.sh` (`-p pdf-model viewer-core viewer-host pdf-transform quorra-transform pdf-vfs
pdf-vfs-ffi pdf-fuse pdf-projfs pdf-archive-convert viewer-ffi viewer-ui viewer-gtk viewer-qt viewer-confined
viewer-accessibility viewer-device`, with `audit-diff`, `pdf-model`'s three gates-profile tests and `fuzz`),
run twice. The first: windows 101 on `pdf-vfs-ffi`'s `policy.restrictions` (fixed; `pdf-fuse` joined the
set) and bins 101 on an sccache reset. The second, on the final source, stamps equal: fmt, clippy, bins,
windows 0; nextest 0 (7753 passed, 69 skipped); audit-diff 0 (failed 0, expected 0); doc, `corpus`,
`raster_golden`, `drawn_while_read`, fuzz 0; conf 100 on this record's placeholder alone, then on its
length; conformance rerun whole on the record as it stands: 0.

**Left, in order.** (1) 2316-R05: `Act::OpeningLinks` and `Act::OpeningRemote` with `ActLevel` arms,
the two levels carried in `viewer_host::Restrictions`, and `native_window::requests`, GTK, Qt, the C
interface and `quorra` reading them there. (2) 2317-C07, in `pdf-sandbox`'s `in_process.rs` only.
(3) 2317-C08, `viewer-confined`'s `worker.rs`. (4) `quorra-print`'s `--restrictions` still takes one
level (ADR 6637): which operation's level answers ADR 4337's loss is to be decided first. (5) Q2302's
answer, then the switches (ADR 6614). (6) Q2296's E14 family.
