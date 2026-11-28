# 2343 — Optional content and forms data exchange, audited

A read-only round over main at `c548d828a`, worked in the worktree `pdf-viewer-audit6`. It read
`pdf-model`'s optional content against ISO 32000-2 §8.11, and its FDF, XFDF and submit-form code
against §12.7.8, §12.7.6.2 (Tables 239 and 240) and XFDF 3.0 (`doc/XFDF_Spec_3.0.pdf`). The
findings are in
[`2343-optional-content-and-forms-data-audit/findings.json`](2343-optional-content-and-forms-data-audit/findings.json),
in review 2038's schema: **12 findings, 2 high, 6 medium and 4 low**. Nothing was built and
nothing was fixed. Each finding names the failing test a fix round writes first.

Reviews 2307 to 2340 and 2038 were checked for overlap, and nothing here is filed twice. Text on an
off layer that is still read back and placed in the text layer is 2321-W02. `/Locked` as a
refusal with no level is 2316-R01. The import-data action's missing level is 2316-R08.
`VisiblePages` over one page is 2038-B51. `/TM` inheritance and the HTML export's `/TM` are 2038-B60
and B61.

## Method

`optional_content.rs` was read whole, and `view/optional_content.rs` with it. Then the interpreter's
`/OC` sites were read: `content/marked.rs`, `run/marked_ops.rs`, `xobject.rs`, `annotations.rs`
and `text/show.rs`. The interaction gate was read too: `annotation::present`, `view/annotations.rs`
and `form::fields`. On the forms side, `forms_data.rs` was read by range (the encoding, the field
reader, `Import`, the matching), along with `view/fields.rs`' import, `xfdf.rs`' reader and
`submission.rs`' FDF and XFDF writers and `chosen`. Two Sonnet passes went further. One traced an
export-and-reimport round trip for choice fields and buttons. The other checked each Table 240 bit
and the viewer-host policy. The round re-read the decisive lines of both.

## What holds

- **Visibility.** The four `/P` policies, `/VE` with `/And`, `/Or` and `/Not`, a depth bound that
  is reported and not answered, and an operand whose group takes no part dropping out of its
  operator. An empty or unresolvable `/OCGs` has no effect, which is Table 97's sentence. `/OC` on
  a form, an image, an annotation and an annotation's appearance form are all honoured, and a
  missing `/OCProperties` makes every `/OC` inert (§8.11.4.2).
- **Configuration.** `/BaseState` and `/ON`/`/OFF` are adjusted and never added. `/Intent` is read
  on both sides, with `All` and the empty configuration array's meaning. `/RBGroups` applies on a
  change and not at open, which is the clause's arrangement, and `/PreserveRB` defaults to true.
- **`/AS`.** The AND across categories and across dictionaries. `Zoom`'s half-open range. Manual
  changes pinned against `View` only. Print and Export as overlays that revert. `User` and
  `Language` left unanswered and reported where no host has said (ADR 1173).
- **Submit-form.** Every Table 240 bit is read at its position. `NoExport`, Include/Exclude,
  IncludeNoValueFields, IncludeAppendSaves into `/Differences`, EmbedForm and ExclFKey hold.
  Sending goes only through `viewer_host::policy::may_submit`, whose four levels default to *ask*.
  The URL's scheme and host are checked before TLS, and redirects are not followed.

## Fix groups

**G1 — an import replaces only what it states (C01).** The most consequential finding. An FDF field
or XFDF `<field>` that states no value clears the target field. So an FDF that only sets a flag,
an appearance or a choice's options erases what the form held, and what the person had typed.

**G2 — a hidden layer hides interaction (C02).** An annotation that an `/OC` group hides draws
nothing but is still clicked, focused and announced. A host also lays its native control over a
widget on an off layer.

**G3 — export and import are inverses (C03, C04).** This program's own FDF does not re-import. A
choice exported by its export value selects nothing when it comes back. A button exported by its
`/Opt` string turns every widget off.

**G4 — XFDF carries what FDF carries (C05, C06).** A multiple selection keeps only its last value
on import and is not written on export. A rich value is not exported in either format, and nothing
says so.

**G5 — FDF strings (C07).** The UTF-8 marker is not treated as Table 246's U+FEFF prefix, and `/RV`
is decoded under an `/Encoding` the table does not apply to it.

**G6 — submit-form (C08, C09).** SubmitPDF with GetMethod sends an empty GET. A query is appended
after a fragment.

**G7 — optional content details (C10).** During a print, the panel compares against the overlay.

**G8 — documentation (C11, C12).** A module comment that tells its own history. A reason that cites
the wrong principle, and a stale `# Errors`.

## Not read

The layer panel in each host. `/Configs`, which the module states it does not read, was not
re-argued. FDF templates (`/Pages`, Tables 251 to 253) and `/EmbeddedFDFs` beyond their reading.
XFDF `<annots>` (`xfdf/annotations.rs`). The HTML-form and multipart bodies past the flag check.
