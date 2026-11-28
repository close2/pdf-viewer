# 2321 — The teaching walks audited against the code they teach

Read-only, on main at `30e5cb712`; no `cargo` command ran. The six walks under `doc/teaching/` were
each followed stage by stage as a student would, against the code and against `doc/md/`: every
named item, every claim of behaviour, every clause and quotation, and what a student would miss.
Each walk had one Sonnet pass with a fixed brief; every high finding and most mediums were then
re-read in the code by the round before they were written down. The findings are in
`doc/reviews/2321-teaching-audit/findings.json` (2038's schema, ids `2321-W01`…).

Review 2312 (A07) already holds the signature walk's `/SigFlags` gate and the bare-identifier hole
in the teaching gate; neither is re-filed here, and A07's fix has not landed (the walk's lines 122
and 168 still name `signature_fields_declared`).

## What the walks get right

The names hold. The several hundred identifiers and paths the passes looked up resolve, as 2312 found, and
a script of this round looked up all 108 backticked `Type::member` pairs the gate does not check:
every one resolves (the one miss is a Qt type). The quotations of the standards the passes checked
are verbatim in `doc/md/`, and every clause number matches the heading its text sits under, with
one exception of fact rather than quotation (W36). The walks fail in a different place: **the
sentences**.

## Findings

59: 5 high, 17 medium, 37 low. The five high ones teach the opposite of the code:

| id | walk | what a student would carry away, and what is true |
|---|---|---|
| W01 | page | "`read_file` returns `FileBytes`; the document is then a slice" — `read_file` returns `Vec<u8>` and is the route for a caller that must hold the bytes; a window opens with `FileBytes::on_disk`, which deliberately has no `Deref` to a slice (`pdf-syntax/src/file.rs:68-73,595-607`). The walk teaches the whole-file read principle 2's incremental parsing forbids. |
| W02 | text | "text on an optional-content layer that is off is not [in the text layer]" — `is_hidden()` gates painting and reports only; `read_code`, `read_back` and `place_in_text_layer` run for every code (`content/text/show.rs:208-233`). The same claim sits in `content/report.rs:1025`'s doc comment, and no test holds it; the failing test decides whether the code or the walk is wrong. |
| W03 | glyph | stated `/Widths` "are the whole table", only the standard 14 may state none, and `/MissingWidth` or 0 is the last step — `metrics.rs::simple_widths` (210-262) fills codes outside `/Widths` from the drawn face (ADR 3046), has an embedded-program branch for a font outside the fourteen with no `/Widths` (ADR 2898), and gives the fourteen `.notdef`'s advance (ADR 2942). |
| W04 | signature | ETSI TS 119 172-3 is "refused by name today" and TS 119 172-2's XML is "owed" — `policy_rules.rs::enforce` dispatches both (`1676-1681`, `enforce_components`, `enforce_xml`). |
| W05 | PDF/A | RFC 0014's ordered `try` list, statement page and operator profiles are "what comes next" — all are built (`archive/config/steps.rs:45`, `archive/statement.rs`, `profiles.rs::operators_profiles`). |

The mediums: the signature walk contradicts itself on whether a broken policy constraint withholds
the verdict (W06; `Verdict::under_policy` does, `verdict.rs:643-655`), omits the fetched copy's
enforcement (W07) and trusted lists as a second anchor source (W08). The page walk confines three
image filters in `filter.rs` where the code confines two in `pdf-model`'s image pipeline (W09), has
the GTK and Qt windows draw with the processor where by default they draw on the device and read
back (W10, `quorra-gtk.rs:151,169`), and names one coverage lane of three (W11). The glyph walk says
a standard 14 name is never answered by an installed font, which `installed_wider` does (W12). The
form walk's save walks "the log" where it walks `ViewState::edited` (W13), and omits that the save
is asked of the restriction policy first, with refuse and ask outcomes (W14) — the one place in
the walks where *A document's restrictions are the reader's to set* is acted out, and it is
missing — and Escape (W15). The PDF/A walk names four remedy shapes of five (W16), states a settle
trigger narrower than `archive/mod.rs:2120-2125`'s three alternatives (W17), quotes a report line
`render` does not write (W18), and misdescribes `decide` and its order (W19, W20). The text walk
omits the provisional first readback and its one re-interpretation (W21, ADR 3285).

The lows (W22–W56) are smaller drifts: a list of what the display list holds that is not `Command`'s
five variants and omits `Shaped`, a diagram box, an omitted repair branch in `Pages::get`, budgets or
fallbacks a stage skips, a walk's commit stamp 31 commits behind its files.

## The gate, and what would have caught these

`tools/conformance/tests/teaching.rs` checks paths, `path::name` pairs, ADR numbers, diagram counts
and the two index pointers (its lines 15–24). It says of itself that it "cannot hold a sentence
true", and leaves that to each walk's maintenance notes and its *Keeping this document true*
section. That arrangement is the finding (W57): nothing reads either. Counted with `git log
--oneline <walk's last commit>..HEAD -- <the files its Depends-on notes name>`, the page walk's 45
files took 118 commits since it was last edited, the PDF/A walk's 20 took 102, text 100, glyph 72,
form 58, signature 52 — and every high finding above is in that drift. A name check, however
complete, would have caught none of W01–W05: each one's names still exist. The check that would is a
stamp — per walk, the content hash of each depended-on file at its last re-read — failing when a file
moves without the walk being re-read and re-stamped. It costs a round that touches `content.rs` a
re-read of one stage, which is the obligation the walks already state and nobody pays.

Two smaller holes: the verbatim checker reads `.rs` files only (`citation.rs:1062-1079`), so a
walk's quotations and clause numbers are held by nothing (W58); and `Type::member` pairs are never
looked up (W59), the second half of 2312-A07's proposal.

## Fix groups, in order

1. **G1-opposite** (W01–W06): the five walks' sentences that teach the opposite, and W02's test
   first, because it may be the code that is wrong.
2. **G2-gate** (W57–W59): the stamp check, calibrated on G1's five; then quotations; then pairs.
3. **G3-page**, **G4-pdfa**, **G5-text**, **G6-glyph**, **G7-form**, **G8-signature**: one re-read
   per walk, in the order of their drift (118, 102, 100, 72, 58, 52 commits), each re-stamped under
   G2's check.

## Two walks the tree lacks

Suggestions, not findings.

- **How a document is opened.** The trailer, the cross-reference table or stream, a linearised
  file's first page, `FileBytes::on_disk`, the repair that rebuilds a broken table
  (`pdf-syntax/src/repair.rs`), and the budgets — the path principle 2 calls the one that usually
  dominates time-to-first-page. The page walk gives it one stage, and that stage is where W01 is.
- **How the confined workers are fed.** The broker opens a document and passes a descriptor; the
  renderer, the JBIG2/JPX decoders, the script and the media worker run under seccomp-BPF and
  Landlock (`pdf-sandbox`, `confined-transport`, `inherited-descriptors`, `viewer-confined`). It is
  principle 3 acted out, and no walk crosses the boundary.

## What was read and not read

Read: the six walks whole (by the passes) and the code each names; the teaching gate; 2312's A07;
the quotations against `doc/md/` and `doc/pdfa/`. Not read: the ADR bodies the walks cite beyond
their titles; the PDF/A walk's run-dependent counts (8 failed and 125 met requirements, three
`xmpMM:History` entries), which need a run this round could not make.
