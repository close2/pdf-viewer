# 2336 — The script engine audited against the JavaScript for Acrobat API Reference

A read-only round on main at `6efcad871`; worked in the worktree `pdf-viewer-audit6`. Nothing was
built, run or fixed. The round compared the form-script event model, the `AF*` library, the
realm's object model and its confinement with ISO 32000-2 §12.6.3, §12.6.4.17 and §12.7.3, and with
Adobe's *JavaScript for Acrobat API Reference* at the pinned commit `ab3b42a7` (A193 answer 7). The
findings are in [`2336-script-engine-audit/findings.json`](2336-script-engine-audit/findings.json),
in review 2333's form of review 2038's schema: **7 findings, none high, 3 medium, 4 low**. Three of
them change a field value a reader sees or saves (S01, S02, S07). The round found no route by which
a script reaches beyond this document and this viewer.

Reviews 2307 to 2333 were checked so that nothing is filed twice. That includes 2316-R06
(`launchURL` and `submitForm` at every level), 2313-S13 (`literal()`'s array length), 2317-C02 (the
worker reaped without a kill), 2311-T10 and 2315-E14 (the `aform` tests and its untyped refusal),
and 2321-W50.

## Method

The reference pages "Event type/name combinations", "Form event processing", "event properties",
"Field properties", "Field methods" and "util methods" were fetched at the pinned commit and read
as text. The tree's path for a field was then read by range: `pdf_model::view::scripts` (`commit`,
`keystroke`, `calculation`, `edits`, `queries`), `pdf_model::aform` (`format`, `keystroke`,
`validate`, `calculate`, `make_number`, the arithmetic), `pdf-script`'s `engine::run`, the event's
installation and read-back in `bridge.rs`, `Field.value` both ways, `surface.rs`'s refusal table,
and `pdf-script-worker`'s start, deadline, death bound and `serve`. The `Scripts` level was read in
`viewer_host::policy`. One narrow reading went to a Sonnet subagent: `util.printd`, `printf`,
`printx` and `scand` against the "util methods" page. Each point it raised was re-read here; see
the next section for what became of them.

## What holds

- **The boundary.** Every member the reference has that leaves the process is refused by name with
  a reason (`surface.rs`: `Net`, `SOAP`, `launchURL`, `submitForm`, `mailDoc`, `openDoc`, `fs`,
  `saveAs`, `importDataObject`'s family, `Collab`, `security`, `global.setPersistent` and
  `subscribe`, and the rest). The worker confines itself before it reads a frame
  (`lockdown::apply_for(Profile::Script)`), closes inherited descriptors first, holds one document's
  realm, answers `app.platform`, `viewerVersion` and `language` as constants, and is killed past a
  250 ms deadline per trigger and abandoned for the document after a bounded number of deaths.
  `Date` answers one moment per trigger.
- **The levels.** `Scripts` defaults to `off`, and at `off` no runner and no process is made; `ask`
  asks once per document, `quorra-confined` is pinned, and a level never widens what a script
  reaches. This is A193's answer (1) as written.
- **The commit order.** `/K` with `willCommit`, then `/V` with `rc` listened to, then `/CO` once in
  the array's order with `event.source`, then `/F` on every field whose value changed — RFC 0008
  section 6.5's reading — and a refused commit puts back what each widget showed.
- **The `AF*` library** behaves as ADR 1578's choices say: an empty value formats to empty, a value
  stating no number is shown as it is, a range validates numbers only, a calculation reads a field
  stating no number as zero, and `AFSimple_Calculate` reads a non-terminal name's descendants.
- **The `util` methods** match the reference's tables token for token. The subagent reported
  `util.printd(0, d)` writing `+07'00` where the reference's example shows `+07'00'`. The code
  follows ISO 32000-2 §7.9.4's `D:YYYYMMDDHHmmSSOHH'mm`, which has no closing apostrophe, and cites
  the clause. Under principle 5 that is correct and not a finding. Its second point, `%+x` printing
  no sign, follows the reference's word "unsigned" for `x`, and is not filed either.

## The findings

- **S01 (medium).** An uncaught throw is treated as a budget stop. A validate or keystroke script
  that sets `event.rc = false` and then throws is accepted. A script's field writes made before a
  refused call are discarded, though RFC 0008 section 4.3 promises the degradation of a Reader with
  those calls turned off.
- **S02 (medium).** A calculated value is never validated. The reference's Field/Calculate entry
  says recalculated fields "may in turn generate additional Field/Validate" events, and RFC 0008
  section 6.5 did not take that sentence.
- **S03 (medium).** A typing keystroke's `event.change` is the whole new text and its selection the
  whole old text (ADR 1591's choice, made for the host interface). Both can be derived exactly from
  the two texts.
- **S04 (low).** `event.value` is always a string, while `Field.value` of the same field reads as a
  number.
- **S05 (low).** `/CO` past 4 096 entries is cut without a sentence.
- **S06 (low).** `/C` with no `/CO` (Table 224 requires it then) calculates nothing, and nothing says
  so.
- **S07 (low).** One-call calculations run per character while script calculations wait for the
  commit, so one form's two kinds of calculation are out of step under the typing.

## Fix groups, in order

1. `script-run-endings` (S01). Decide by ADR what a script's own throw keeps, apart from a budget
   stop, and read `rc` back from a run that threw.
2. `event-order` (S02, S07). Validate a calculated value, and calculate after the commit only.
3. `event-fields` (S03, S04). Derive `change` and the selection from the old and new text, and
   state `event.value`'s type as an ADR.
4. `calculation-order` (S05, S06). Say the cut, and say the missing `/CO`.

## What was not read

- The `AF*` date and number formatting beyond the four operations' entry points (`number.rs`'s
  rounding and separators, `date.rs`'s picture parser). These were last tested under 2311-T10.
- `choices.rs`, `pages.rs`, `annotations.rs`, `bookmarks.rs`, `window.rs`, the XFA realm
  (`xfa.rs`, `worker/form.rs`, which review 2318 covered) and the wire codecs (`wire.rs`,
  `form_wire.rs`).
- Whether Validate and Format at a combo box are handed the face value, as the reference says. The
  tree stores a choice's `/V` as its option's label, which may already be the face, and the round
  did not settle whether `getField().value` should then answer the export value.
- The timers' floors and the late-refusal path of a question answered after its run
  (`hold_before`).
