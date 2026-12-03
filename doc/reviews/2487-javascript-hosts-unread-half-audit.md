# 2487 — The JavaScript host's unread half, audited

Round 2487 was read-only. It audited main at `f87d2bfed` and worked in the worktree
`pdf-viewer-audit`. It read what review 2483 named as not read: `pdf-script`'s choices,
annotations, bookmarks, window and form realm (`engine/xfa.rs`), the rest of the bridge, `depth.rs`,
`guard.rs` and the wire codecs. It also read `pdf-script-worker`'s form conversation and form wire,
and `pdf-model`'s `aform/number.rs` and `aform/date.rs`. They were read as a hostile document's
script would probe them. The findings are in
[`2487-javascript-hosts-unread-half-audit/findings.json`](2487-javascript-hosts-unread-half-audit/findings.json),
in 2038's schema. There are 6 findings: 2 medium and 4 low. Nothing was fixed, and no `cargo`
command ran. XFA 3.3 was read in `doc/md/XFA-3_3.md` at pages 90 to 115, 379, 398 to 404 and 413
to 415.

Earlier findings that are not filed again: 2483-J01 to J08 (J05 is extended by H04 below, not
repeated), 2385-W03 and W10, 2336-S01 to S07, 2318-X01 to X18, 2480-F01 to F11, 2466-B01 to B07,
and 2313's acceptance of work inside one native call as the process's to bound (ADRs 1590, 1609).

## What a script reaches — holds

- **The window** (`window.rs`). `zoom`, `zoomType`, `layout` and `scroll` are requests. The host
  carries them out for the document in front only (`viewer/scripts.rs`
  `carry_out_view_requests`), and a document behind another keeps at most `MAX_VIEW_CHANGES` of
  them. `app.goBack` and `goForward` are steps along the open document's own history (`open.history`),
  capped at `history::MAX_VIEWS`. They never cross to another document.
- **The outline** (`bookmarks.rs`). Items are the outline the realm was told. `execute()` notes an
  edit, which the view state checks against the told items and caps at `MAX_BOOKMARK_REQUESTS`.
  Every write is refused as structure.
- **Annotations** (`annotations.rs`). Three properties are written (`hidden`, `popupOpen`, and
  `contents` on FreeText and Text), each an edit. The rest are refused by name.
- **Choices** (`choices.rs`). `/Opt` rewrites are edits capped at `MAX_PAGES`. Indices are checked
  against the options. A widget index past a field's widgets is reported, not applied
  (`edits.rs` `apply_property`). Colours are clamped to Table 192's range where they are written
  (`appearance.rs` `colour_array`).
- **The form realm**. The form never enters the realm. Every name, value and assignment is a
  question to the host, and the host checks every number and holds the run to `MAX_QUESTIONS`,
  `MAX_NODES`, `MAX_VALUE_BYTES`, the activation's text room and the deadline. `$form`, `$data` and
  the other DOMs are refused by name. Paths in strings (`Step::path`) are parsed without recursion,
  to 64 steps. The host's search recurses only through nameless template containers, which
  `xfa-form`'s `MAX_DEPTH` of 256 bounds.

## The form realm against XFA 3.3

- **H01 (medium).** `this.resolveNode("Tax")` reads only the container's children, while
  `xfa.resolveNode("Tax")` runs page 114's search. Pages 107 and 108 give relative expressions to
  "the methods of the $xfa object or the current container" alike. The calculation is lost, or with
  `resolveNodes` it silently sums an empty list.
- **H02.** Page 413's naked reference to a property of `this` (`rawValue` for `this.rawValue`) ends
  in a `ReferenceError`. The scope finds containers only, and Boa keeps the global object apart from
  the global `this` that the container is the prototype of.
- **H03.** A container's number sits under a symbol on the proxy's target. Lists use the same
  symbol. The proxy has no `ownKeys` or `defineProperty` trap, so a script reads the symbol, forges
  containers and confuses lists with them. Reach stays inside the form, but a read through a
  rewritten number is not recorded as a dependency.
- **H05.** A run's steps are counted in whole slices before the last. A short run reports 0, and a
  run that met a caught refusal reports 0, so the activation's step budget does not hold.

## Recursion a script controls

- **The text.** `depth.rs` was read whole (the scan, the classes, ASI reset only between two
  operands). A tagged template across a line break, `of`, `in` and `instanceof` do not reset the
  sum, so nesting cannot hide behind a line break. `eval` and `Function` pass the same check in both
  realms, because the form realm installs the same `Hooks`.
- **RegExp.** Boa's `RegExp` parser is `regress` 0.12.0. It counts its own nesting and refuses past
  `MAX_NESTING_DEPTH` = 256 (`types.rs:23`, `parse.rs:510`, `:1180`), so it does not have J05's
  unbounded depth. Matching runs regress's backtracker to its end inside one native call. Catastrophic
  backtracking is therefore stopped by the host's 250 ms kill and counts a death, which is the class
  ADRs 1590 and 1609 accept, and is not filed. Whether 256 levels of the parser, the IR walk and
  the emitter fit an 8 MiB stack was not measured.
- **H04 (medium).** Values nested at run time reach `JSON.stringify`, `flat(Infinity)` and an
  array's `toString`/`join`. Each recurses in Rust, and Boa's recursion check does not count a
  native calling a native. The result is a lost worker in place of a typed stop, and an aborted
  process in the in-process `Engine`. J05's proposed fix screens text and reaches none of these.
- **Boa's collector.** It marks with a queue (`boa_gc` 0.22 `mark_heap`), so a deep object graph
  costs no stack there.

## The wire — holds

`pdf_script::wire` reads every count against `MAX_ITEMS` and pushes, never reserving from a count.
Strings are taken from the bytes that remain, and a decode ends with `finish`. `form_wire` holds a
path to 64 steps and a name to 4 096 bytes before it reserves. It holds a node list to 65 536,
checked against the remaining bytes before `with_capacity`. A value is held to 1 MiB and a
sentence to 4 096 bytes, and trailing bytes refuse. `pdf-script-worker`'s `decode_run` holds a
script to `MAX_SCRIPT_BYTES` and refuses a request that carries one of its own. Nothing is trusted
before its bound.

## Work inside a call

**H06.** Each annotation write and layer switch clones the whole list, though only the first clone
is kept. `setItems` maps the selection quadratically. With 20 000 annotations, an honest loop that
hides them all outruns the wall check and is killed.

## AFNumber and AFDate

The reference does not describe the `AF*` functions (ADR 1578 says so, and 2483 saw the same), so
no expected value can come from it. What can be checked was checked:

- `number_text` follows ECMA-262's Number-to-String placement rule step for step: `k ≤ n ≤ 21`,
  `0 < n ≤ 21`, `−6 < n ≤ 0`, and the exponent form.
- `rounded` is half away from zero on the shortest decimal digits, with the sign dropped at zero.
- Grouping counts from the decimal point.
- Every caller holds places to `MAX_PLACES` before `rounded` pads.
- `printd`'s place-holder table and `scand`'s two-digit-year horizon are as 2483 read them.
- `parse_date` is linear in its text and refuses dates that do not exist.

Each departure is a choice that ADR 1578 names. Nothing is filed here.

## Fix groups, in order

1. G3-engine-containment (H04, with 2483's J05 and J06): one depth budget for text and for values.
2. G1-form-som-reading (H01, H02): the current container's methods and members as pages 107 and
   413 give them.
3. G2-form-realm-object-integrity (H03).
4. G5-bridge-per-call-cost (H06).
5. G4-form-step-accounting (H05).

## What was read, and what was not

Read whole:

- `pdf-script`: `engine/xfa.rs` (1–860), `engine/guard.rs` (1–255), `engine/window.rs` (87–124,
  221–329), `engine/bookmarks.rs` (1–273), and `depth.rs` (1–480).
- `pdf-script-worker`: `worker/form.rs` (1–298).
- `pdf-model`: `aform/number.rs` (1–540) and `aform/date.rs` (60–552).

Read in part:

- `engine/annotations.rs` (1–45, 112–183, 347–423).
- `engine/choices.rs` (1–40, 104–168, 308–392, 506–569).
- `engine/bridge.rs`: `get_field` to `terminals` (890–1135), `get_array`, `set_focus`,
  `write_value` (1624–1686), `colour_of` (1705–1745), `call_library` (1806–1876), and `literals`
  to `EventText` (1945–2074).
- `wire.rs` (1–110, 1150–1240, 1630–1685).
- `pdf-script-worker`'s `wire.rs` (149–215, 260–300) and `form_wire.rs` (133–385).
- `client.rs`'s form conversation (1083–1188).

Also read: `pdf-model`'s `xfa/calculate.rs` (`Step::path`, `resolve`, `value`, `set`),
`xfa-form`'s `template.rs` (`named_within`, `unqualified`, `own_index`), `view/scripts/edits.rs`
(`choose`, `apply_property`, the view-change cap), `viewer-core`'s `viewer/scripts.rs`
(`carry_out_view_requests`), and `members.rs`'s `switch`. In boa_engine 0.22.0: `realm.rs`,
`check_runtime_limits`, the native call path, JSON's serialiser and `flatten_into_array`; in regress
0.12.0, the parser's depth bound; in boa_gc 0.22.0, the marking queue.

Not read:

- The bridge's `field_prototype`, `read_property` and `write_property` beyond the colour arm,
  `typographic` and `style_of` (2483 read `typographic`), `helper`, `document`, `constants`, and
  `begin`.
- `wire.rs`'s per-type encoders between 110 and 1150.
- `choices.rs`'s `get_item_at`, `export_values` and `delete_item_at` bodies.
- `annotations.rs`'s `read`.
- `pdf-model`'s `aform/mod.rs` dispatch beyond the places bound, and `aform/call.rs`.
- The sizes of Boa's serialiser frames and of regress's parse frames, which H04's test and the
  RegExp note leave to a measurement.
- Adobe's reference was not fetched. The members audited here cite it without quoting, and their
  meanings are the ADRs' documented choices.
