# 2489 — XFA on main: the form crate and the model's packets, against XFA 3.3 and A1607

Round 2489, read-only, on main at `4c4b087cd`, worked in the worktree `pdf-viewer-audit`. It audited
`crates/xfa-form` (the crate ADR 4277 split out of `pdf_model::xfa`) and what stayed in
`crates/pdf-model/src/xfa.rs` and `xfa/`, against the owner's `doc/questions/A1607`, ADRs 4277 and
4278, and XFA 3.3 (cited by printed page and paraphrased). The findings are in
[`2489-xfa-on-main-audit/findings.json`](2489-xfa-on-main-audit/findings.json), in 2038's schema:
15 findings, 1 high, 7 medium and 7 low. Nothing was fixed, and no `cargo` command ran. Round 2463's
conversion branch was not read.

## Not re-filed

Reviews 2318 (X01–X18), 2374 (L01–L06), 2271-B04, 2467-L03, 2474-G05, 2480, 2483-J08 and 2487 were
read for their XFA findings first. Their merge findings moved with the code into `xfa-form` and still
stand; none is repeated here. 2374-L06(a), a `presence` not inherited, now reaches the layout too
(a visible field under an `invisible` subform is drawn), and is that finding's, not a new one.

## What held

- **No PDF type crosses the boundary.** `xfa-form`'s manifest names `thiserror` and `xmlparser`
  only, and `tools/conformance/tests/xfa_form_boundary.rs` reads `cargo tree -e normal` for any
  `pdf-*` package; a non-prefixed workspace crate would still bring its `pdf-*` dependencies into
  that graph, so the gate is real for types. It cannot see PDF *vocabulary*, which is Z07.
- **Unstable is said**: the crate documentation's *Stability* section and version 0.1.0.
- **The XML reader is bounded** in depth (256), elements (2^20) and processing instructions, and
  expands only XML's five entities and numeric references, so a declared entity cannot amplify.
  What it does not bound or note is Z08 and Z09.
- **The static half is AcroForm-first.** No display path reads a `datasets` value: the only readers
  of `Datasets::value` and `Resource::read` outside the model are a census example, tests, and
  `submission.rs`'s packaging.
- **The redaction empties, never covers**, and empties a value rather than removing its node,
  for the reason its module gives; it goes whole on `/NeedsRendering`, a dynamic template, a
  config's mapping rules and an unresolved name. Z11 is two uncertainties that pass that rule.

## The findings, by what they cost

**Time.** Z01: the positioned layout scans every placed node to find a node's members, and every
Form DOM child for each template member, so its node budget bounds count and not work; nothing
fuzzes it. It is high because the conversion slice puts it on page one's path.

**A valid template laid out wrong, and said nowhere.** The layout module promises that what it
does not place is declined by name. Z02 (a field laid out as its raw value whatever its `ui` or
output picture), Z03 (rich text, images and typed values in a draw treated as figures that do not
grow, against Appendix B), Z04 (`caption` reserve and `para` alignment ignored; Example 8.6),
Z05 (a field's template default never reaches the Form DOM, p. 182) and Z06 (prototypes, pp.
225–227, neither resolved nor noted, which also lets `dynamic()` class a dynamic template static)
each break that promise on a template the specification prints or allows.

**The crate's boundary.** Z07: `datasets` speaks ISO 32000-2 (`/V`, Table 230, §12.7.5.2.3, §K.2's
writer rule) inside the crate A1607 gives no PDF object. Z13: the layout tree names Form DOM nodes
no host can read, and its page has no size (`medium` unread).

**The reader.** Z08 (the crate's own unchecked-bytes entry points never apply
`MAX_PACKET_BYTES`), Z09 (duplicate attributes, illegal and signed character references accepted
silently), Z10 (a `contentArea`'s absent mandatory size inferred under "not a repair"), Z14 (a
time zone not checked for its sign; null formatted as empty, from a Sonnet reading checked here).

**The PDF side.** Z11: a repeated packet name and an unreadable `config` both leave the redaction
"certain". **Records.** Z12 (XFA prose quoted verbatim, against ADR 2877) and Z15 (todo/78 section
3 stale).

## What was read

Whole: `xfa-form`'s `lib.rs`, `packet.rs`, `layout.rs`, `template/geometry.rs`, `xml.rs` (1–620),
`merge.rs` (1–605, 805–866), the layout tests' names, pages and the five tests quoted above;
`pdf-model`'s `xfa/redaction.rs`, `xfa/submit.rs`, `xfa.rs` (181–280). In part: `template.rs`
(the `Noted` and `Container` declarations, 652–860), `datasets.rs` (1–120), `config.rs` (1–40 and
its public functions), `locale.rs` (1–60), `xml/tokens.rs` (1–50), `package.rs` (1–60),
`canonical.rs` (195–262), `picture/format.rs` (50–66). A Sonnet subagent read `canonical.rs` and
`picture/format.rs` whole against chapters 24 and 26; two of its seven items are Z14, three are the
specification contradicting itself (a fraction of exactly three digits against Example 24.3; `%`
divided by 100 in prose and multiplied in Example 26.27; exponents in canonical numbers, which
`decimal` refuses by a stated choice) and two are unbuilt symbols (`w`, `WW`, `z`, `zz`, `Z`) that
answer `None` rather than guess.

Not read: `picture.rs` (2318-X16 to X18 hold it), `merge.rs` 606–804 (2374's), `datasets.rs`
past 120, `template/event.rs` past 81, `calculate`, `calculate/activate.rs`, `event.rs`,
`validity.rs` and `validate.rs` (2318, 2480 and 2487 audited them; the "scripts through data"
interface A1607 asks for is todo/78's slice 6 and unbuilt).

## Fix groups, in order

1. **G1-layout-bounds** (Z01, Z08): linear layout and a byte bound in the crate, with a layout fuzz
   target, before the conversion slice puts `lay_out` on page one.
2. **G3-template-reading** (Z05, Z06): defaults and prototypes, because both change the Form DOM
   every later slice reads.
3. **G2-layout-content** (Z02, Z03, Z04): decline what is not laid out, then lay it.
4. **G6-pdf-side** (Z11).
5. **G4-crate-boundary** (Z07, Z13): before the API is stabilised and a C ABI drawn.
6. **G5-xml-reader** (Z09, Z10, Z14).
7. **G7-docs** (Z12, Z15).
