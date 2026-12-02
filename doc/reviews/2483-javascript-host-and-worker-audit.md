# 2483 — The JavaScript host and its worker, audited

Round 2483 was read-only. It audited main at `d3969a7ca` and worked in the worktree
`pdf-viewer-audit`. The subject is `pdf-script` (the realm, the bridge, the surface and the budgets)
and `pdf-script-worker` (the host's `ScriptWorker` and the confined `serve` loop). They were read
as a hostile document's script would probe them. The findings are in
[`2483-javascript-host-and-worker-audit/findings.json`](2483-javascript-host-and-worker-audit/findings.json),
in 2038's schema. There are 8 findings: 1 high, 4 medium and 3 low. Nothing was fixed, and no
`cargo` command ran. Adobe's *JavaScript for Acrobat API Reference* was read at
`adobe/dc-acrobat-sdk-docs` commit `ab3b42a7`, the commit `pdf-script` cites, on its `setInterval`,
`setTimeOut`, `printd`, `printf`, `printx` and `scand` entries. It is cited and paraphrased here.

Earlier findings that are not filed again: 2336-S01 to S07, 2385-W03 (alert and response text),
W10 (counters), 2316-R06 (`launchURL` and `submitForm` at every level), 2317-C02, 2313-S13,
2466-B03, 2480-F02/F03 (the FormCalc side), and 2309-P02/P03.

## What a script reaches — holds

- **The objects.** `this` is the global object, holding the document's members. Beside it are
  `app`, `event`, `util`, `console`, `global`, `color` and the `AF*` library. Every member that
  RFC 0008 section 4.3 excludes is in `surface::EXCLUDED`, with its reason, and throws a
  `NotAllowedError` that is recorded whether or not the script catches it. That covers network,
  files, other documents, mail, printing, privileged contexts, signatures, structure changes and
  media. `documentFileName` is refused by its own reason. `app.activeDocs` answers this document
  alone. `global` is an ordinary object of the realm, and `setPersistent` and `subscribe` are refused.
  One `ScriptWorker`, and so one realm, is made for each document (`viewer_core::scripting::runner_for`).
- **No mutation of the document.** What a script does comes back as `ScriptEdit` values: field
  values and properties, focus, page, layer, annotation, timer, beep, view and console. The view
  state applies them beside a person's typing. `this.dirty` is read back but never moves the host's
  mark (ADR 1626). Nothing in either crate holds a `pdf_syntax::Document`.
- **The level.** `viewer_host::policy::Scripts` has four levels, with `off` the default. It is turned
  into `viewer_core::Scripting` in one function (`scripting`). At `off` no runner exists and no
  process starts. At `ask` a `Withheld` runner waits on the one question per document, and a yes
  re-runs the open sequence in the new realm. Tier 2 is not a level (RFC 0008 section 6.3), so
  excluded calls throw at every level, and that is the scope exclusion, not a restriction.
- **The clock.** `Date` answers the request's moment for the whole run, never earlier than before,
  so a script cannot time the host. `eval` and `Function` are held to the text's depth budgets.

## The budgets — where they give

The worker's per-run budgets hold: 100 ms of wall time at each slice, 40 M steps, loop, recursion
and stack limits, the size guards, the 250 ms kill from outside, and four deaths before scripts stop.
What does not hold is above and beside a single run:

- **J01 (high).** Timers are the one sequence with no sequence budget, and they recur. 64 intervals
  at 16 ms, each spending its 100 ms and ending as an ordinary `Exceeded`, run 6.4 s of script on
  quorra's event-loop thread at every `Tick`, without end. One such interval keeps the thread about
  86 % busy. Nothing lets go of a timer whose runs are always stopped.
- **J02.** `refresh_formatted`, the walk of `/F` scripts, has no sequence budget either. ADR 3469
  says that every sequence is held to `MAX_SEQUENCE_TIME`.
- **J05.** `JSON.parse` reaches Boa's recursive parser with a string built at run time, and no
  guard sees it. Two thousand `[` cost a lost worker in place of a typed stop. In the in-process
  `Engine` they abort the process.
- **J06.** The public in-process `Engine` has no deadline. Work inside a native's callback never
  yields to the poll loop (Boa's `JsObject::call` runs `Context::run`), and `recv()` waits for good.

## What the script hands the host

- **J04.** `console.println` lines and thrown values reach quorra's terminal through
  `Event::Reported` and `println!("note: …")` with no escaping. The thrown value is not even cut to
  a length. This is a second path beside 2385-W03's alert text, in the same fix group.

## The library against the reference

- `util.printf` matches the reference's grammar: `nDecSep` 0 to 3, the four flags, width and
  precision, the conversions `d f s x`, and the rule that arguments equal conversions. Its output is
  sized before it is built. `util.printx`'s mask table is followed. The reference's HTML renders the
  escape row ambiguously, and the tree's reading of `\` was left as it is. `printd`'s place-holders
  and its numbered formats follow the page, the format-1 reading being a documented choice. `scand`
  applies the two-digit-year horizon the page states.
- **J03.** Every run's local time is Universal Time: the worker's host passes offset 0. And the
  engine's hook ignores the moment, so a daylight-saving change could not be honoured anyway.
- **J08.** `printd`'s `bXFAPicture` is refused because Annex K permits a processor not to implement
  XFA. The tree now formats XFA picture clauses (`xfa-form`), and the owner lifted XFA's dynamic half.
- The `AF*` functions are documented choices (ADR 1578), since the reference does not describe
  them. Their bodies were not re-read here (see below).

## Event order

`commit.rs` runs `/K` with `willCommit`, then `/V`, then the `/CO` walk with `source`, then `/F`.
That is RFC 0008 section 6.5's order, read off the reference's "Form event processing" diagram.
This round checked the order of the calls and not each event's properties, which 2336 audited.

## Robustness

- **J07.** Timer expressions are held as scripts, keyed by their text, with no eviction on either
  side. A counter in a `setTimeOut` expression exhausts the worker's 8 192 slots in minutes. After
  that, every script of the document not yet held is refused.

## What was read, and what was not

Read: `pdf-script`'s `lib.rs`, `viewer.rs`, `surface.rs`, `request.rs` (Budget),
`outcome.rs` (sentences), `engine/mod.rs` whole, `engine/bridge.rs` (install, `document`,
`printx`, `printd`, `typographic`), `engine/members.rs` (`global`, timers, `dirty`, `printf`),
`engine/pages.rs` (`activeDocs`), `engine/util.rs` (`scand`), and `guard.rs`'s header. Also read:
`pdf-script-worker`'s `lib.rs`, the bin, `worker.rs` (serve, the asker, frames, `Held`), and
`client.rs` (the module text, `run_event`, `start_host`, `queue`, `exchange`). Then
`pdf-model`'s `aform/printf.rs`, `aform/mask.rs`, `view/script_timers.rs`,
`view/scripts/calculation.rs` and the commit-order calls. From `viewer-host`, the script policy;
from `viewer-core`, `scripting.rs` and `viewer/scripts.rs`; and quorra's dispatch of reports and
questions. In boa_engine 0.22.0: `run_async_with_budget`, `run`, `JsObject::call` and `JSON.parse`.

Not read: `choices.rs`, `annotations.rs`, `bookmarks.rs`, `window.rs`, `engine/xfa.rs`,
`worker/form.rs` and `form_wire.rs` (2318 and 2480 cover the form side), the wire codecs (2385),
`depth.rs`'s body, `guard.rs`'s body, the rest of `bridge.rs` (`getField`, property writes,
`literal`), `aform/number.rs` and `aform/date.rs`'s bodies, regress's parser (J05's open half), and
the confinement profile (2466).
