# 2398 — The teaching walks re-audited after the fixes

Read-only, on main at `8f01d8ddd`; no `cargo` command ran. I worked in the worktree
`pdf-viewer-audit6`. The six walks under `doc/teaching/` were followed again as a student would,
stage by stage, against the code as it is now: whether each of review 2321's 59 findings is closed,
open or worse, what the 83 commits since 2321's base (`30e5cb712`) moved under the walks, whether
the diagrams and the cited ADRs still hold, and whether each walk ends where a student can run
something. Each walk had one Sonnet pass with a fixed brief; every high finding and most mediums
were re-read in the code by the round before they were written down. The findings are in
`doc/reviews/2398-teaching-walks-reaudit/findings.json` (2038's schema, ids `2398-T01`…).
2321's findings are not re-filed; their status is the table below.

## 2321, a day later

One commit touched a walk since 2321: `1b1190d29` rewrote the signature walk. Nothing touched
the teaching gate (`tools/conformance/tests/teaching.rs`) or the verbatim checker.

| status | 2321 findings |
|---|---|
| closed | W04, W06, W56 (signature walk, by `1b1190d29`); 2312-A07 closed with them (`signature_fields_declared` is gone, ADR 2814) |
| open, unchanged | W01, W02, W03, W05, W07–W13, W15–W18, W20–W52, W54, W55, W58, W59 |
| worse | W14 (the save now also meets a signed-revision refusal ahead of the policy, T10), W19 (`decide` now also answers by photograph and by written intents before any table lookup, ADRs 2516, 3193, 3997), W53 (the window reads `report::Due`, not `owed`), W57 (below) |

Five of 2321's G1 findings remain: W01, W02, W03 and W05 still teach the opposite of the code. W02 is
still the one where the code may be what is wrong. Its test comes first. Review 2368 confirmed the
same.

**W57 is worse, and today's commits show the mechanism.** Two of this review's four high
findings were added on 2026-11-29, after 2321 filed W57. `44731a9ec` (ADR 3953) changed
`view/writing.rs` (T01), and `3098ba95e` (ADR 4007) changed `view/fields.rs` and `editing.rs`
(T02). The form walk names both files, six and seven times, and neither commit opened the walk.
The other two highs show a second hole. `1b1190d29` rewrote the signature walk "to follow the
code", and the rewrite re-read the sentences its own change touched. It kept two sentences
(T03, T04) that ADRs 2714 and 2724 had already made false three weeks earlier. 2321 missed both.
A per-file stamp, 2321's proposal, catches the first kind. Only a whole-stage re-read under that
stamp catches the second. A re-read scoped to the diff does not.

Drift since each walk's own last edit, counted as `git log --oneline <walk's last commit>..HEAD --
<the crates/raster/tools files the walk names that exist>`: page 154 commits, PDF/A 124, text 111,
glyph 86, form 74, signature 4.

## Findings

30 findings: 4 high, 10 medium, 16 low. The four high ones teach the opposite of the code:

| id | walk | what a student would carry away, and what is true |
|---|---|---|
| T01 | form | The save writes the appearance "under stream 5's own object number … no object is orphaned". Since ADR 3953, `write_appearance` allocates a new object and puts `/AP /N` on the widget. Stream 5 stays in the file, unreferenced by design (`view/writing.rs:1329-1330`). |
| T02 | form | The policy is asked once, and `set_field` always drops read-only widgets. Since ADR 4007, read-only is the reader's restriction. Two questions are asked and the stricter one wins. Below level `on`, the flag is lifted and the field takes the value (`editing.rs:627-646`, `fields.rs:355`). |
| T03 | signature | The path validation "omits the policy tree and name constraints". Both are implemented (`trust/policies.rs`, `trust/names.rs`, ADR 2724). |
| T04 | signature | "The trust conditions are not evaluated as verdicts." ADR 2714 evaluates them, over a path built to the policy's own trust points (`policy_rules/certification_path.rs`), and ADRs 2720 and 2787 add the revocation and attribute conditions. |

The mediums:

- The page walk feeds `Page::content` into the interpreter, which reads through
  `ContentReader::for_page`'s window and never assembles the stream (T05). It names `open::interpret`
  as the draw path, where the draw path is `interpret_to_draw` or `first_read` (T06).
- The PDF/A walk has one refusal route of four (T07).
- The glyph walk teaches a silent unhinted redraw that ADR 3894 now reports (T08).
- The text walk reads `/ActualText` and its siblings only from the property list. The code also
  reads them from the structure element, outermost wins (T09).
- The form walk omits the signed-revision refusal that no level lifts (T10, ADR 3992). It also
  omits the save's other writers and the XFA datasets packet (T11).
- The signature walk calls every tail on a CAdES or RFC 3161 signature a broken `shall`, where
  `covers_its_revision` decides (T12, ADR 3230). It also omits `Anchored::listed` and the
  verdict's `Standing` (T13).
- **No walk ends where a student can run its example (T14).** Each walk spells out one command,
  `cargo test -p conformance --test teaching`, and that command checks the document and not the
  code. No walk's example has a fixture in the tree. The routes to one exist:
  `crates/pdf-model/examples/render_at.rs` and `readback.rs`,
  `cargo test -p viewer-core --test tagged_copy` and `--test field_commit`,
  `quorra-transform archive`, and `quorra`. A fixture per walk, with a test that runs the walk's
  command over it and asserts what the walk prints, would also make the PDF/A walk's
  run-dependent counts checked rather than "read off a run".

The lows (T15–T30) are smaller drifts:

- ADR 4018 supersedes part of ADR 0395.
- The confined protocol carries no `RenderReady` or `NeedsRender`.
- Two misnamed pointers.
- `TheFence` is called "final".
- A field name is wrong.
- "The clause's order" is a sentence the clause does not print. 2368 found the behaviour holds.
- ADR 3625's XObjects, the gap's place in the call order, `/OC` and `/AF`, `Query::Text`, and the
  null-font report.
- The Tab edge in the form diagram, `/MaxLen` and the per-edit recalculation.
- A code comment that cites a test that does not exist.
- A commit-and-round stamp in the signature walk, against ADR 1023.
- brainpoolP512r1 has moved to `pdf-pki`.

## What still holds

All `path::name` pairs the passes followed resolve. The walks' quotations of ISO 32000-2 that
were spot-checked (§7.5.4, §7.8.2, §9.6.5.2, §12.8.1, Table 22, the form walk's) are verbatim in
`doc/md/`, and the stage diagrams' call orders match the code outside the findings above.
The sentences `1b1190d29` rewrote match the code: `Binding`, `under_policy`, the latest revocation
answer, `OnHold` and `Compared`.

## Fix groups, in order

1. **H1-opposite** (T01–T04, with 2321's open W01, W02, W03, W05): the eight sentences that teach
   the opposite, and W02's test first. T01 and T02 are a day old and the form walk is
   cheapest to correct while ADRs 3953 and 4007 are fresh.
2. **H2-gate** (T14, T29, with 2321's W57–W59): the stamp, under which a stage is re-read whole and
   not only the sentence a diff touched; one fixture and one command per walk, asserted; no
   commit or round stamp in a walk.
3. **H3-page**, **H4-pdfa**, **H5-text**, **H6-glyph**, **H7-form**, **H8-signature**: one whole
   re-read per walk, each closing 2321's open findings for that walk and this review's together, in
   the order of their drift (154, 124, 111, 86, 74, 4 commits), each re-stamped under H2's check.

## What was read and not read

Read: the six walks whole (by the passes) and the code each names, the commits since `30e5cb712`
that touch the walks' files, the ADRs the findings cite, review 2321 and its findings, and review
2368's word on §9.10.2. Not read: the walks' run-dependent figures (the PDF/A walk's counts and
exit-4 line, the glyph walk's figures, the signature walk's four example lines), which need runs
this round could not make; the ADR bodies beyond the ones cited; the two walks 2321 proposed, which
still do not exist.
