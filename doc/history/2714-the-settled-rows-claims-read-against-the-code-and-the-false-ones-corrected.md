# 2714 — The settled rows' claims read against the code, and the false ones corrected

2026-12-10, `pdf-viewer-lane7` on branch `round-2714` (b86624a8f, `main`).
**The ten rows round 2711 swept for counts.** Each claim was read against the code and the
clause (helpers' censuses re-checked here before any edit; one helper finding, that `pages`
does not warn of lost protection, was wrong: it warns through `merge::write`). §11.6.3 reads
true. Corrected: §7.6.6 (`encrypted-attachment.pdf` asks for the password, it does not display);
§7.6.4.2 (`Operation::bit` maps seven operations, not two; the policy has a level per
`RestrictionPolicy::OPERATIONS` entry with two non-`Off` defaults, not six; the calibration
re-taken, still six failures); §8.6.5.5 (`B2A0`/`B2A1`/`B2A2` by intent, ADR 2757;
`component_range`); §7.8.2 (`HeldContent` is gone, the cell is windowed since ADR 0430);
§7.8.3 (a hidden `gs`/`scn` miss is still reported; the fourteen-name fallback is a heuristic,
ADR 2812; `issue8702.pdf` is listed for another reason); §9.6.4 (the `d1` comment's file);
§9.8.3.3 (`/StemV` is read as a weight fallback; the census re-run finds `VerticalText.pdf`'s
class stating a differing `/StemV`, so "no page moves" is no longer claimed; counts out);
§7.3.3 (A31 and A39 are answered, the accessor owed per ADR 2564); §7.3.8.2 (EXAMPLE 3 is
§7.3.10's, Table 5 says only "Required", data is a view of the file per ADR 4593, LZW shares
Flate's arm). `parsing.rs` carried the same Table 5 misquotation and `command.rs` two stale
policy comments; both corrected.
**From §7.5.8.2 on.** Read true: §7.5.8.2, §7.6.5.2, §7.7.3.4, §7.9.2.1, §7.9.4, §8.7.2, §9.2.4,
§9.4.1. Corrected: §7.6.2 (`/SubFilter` opens the public-key handlers), §7.7.3.2
(`leaves_under` differs from `count_leaves` in three ways, now said), §7.10.5.2 (at least 100
entries; `MAX_STACK` is 1000), §7.11.3 (`/Type` not consulted; `/Thumb` counted as a stream;
`Alternative` and `Unspecified` written on this tree's own specifications), §8.4.5 (an
unusable `/SMask` clears the mask too), §8.5.3.2 (ADR 3495's recount), §8.6.6.5
(`--separations` is the control), §8.7.3 (ADR 0160's rule, not ADR 0463), §9.3.6 and
§9.7.6.1 (renderers' and corpus figures out, ADRs 0396 and 0844 hold them), §9.8.2 (the
validator's `is_symbolic` is `pdf_font::stated`'s).
**Test.** `encryption.rs::a_crypt_filter_whose_method_is_none_is_refused_by_name` bites (`/CFM /None`
planted as `Identity`, reverted). **Q2215** filed. `names` 0; `verbatim` 3166, 3039, 0, 0, 127.

**Gates.** `final.sh` over `pdf-syntax`, `viewer-core`, `conformance`: fmt 0, clippy 0, bins 0,
nextest 100 (1861 run, 1 failed: this paragraph's statuses; `audit-diff.py` failed 1, expected 0),
doc 0, conf 100 (the same test); conformance re-run after this paragraph. No fuzz, no Windows lint.

**Left, in order.** (1) `pdf_transform::update::leaves_under` made to read a node as
`count_leaves` does (depth bound, on-path cycle, direct-dictionary kids), or the reader's walk
shared. (2) The rows from §8.7.4.4 on not read here: §8.7.4.4, §8.7.4.5.7, §8.9.5.1, §8.9.5.4,
§8.9.7, §9.4.2, §9.6.2.1, §9.6.5.4, §9.7.4.2, §9.7.5.2, §9.8.1, §9.9, §11.4.7, §11.5.3, §11.6.5.2,
§11.7.2, §11.7.4.4, §11.7.5.3. (3) §7.9.4's dateless `code` paths, after 2712. (4) Q2215.
