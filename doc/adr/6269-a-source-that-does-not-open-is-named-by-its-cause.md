# 6269 — A source that does not open is named by its cause

Session 2758. Status: **accepted**. Context: ADR 0852 §4, ADR 5821, ADR 5974, ADR 6253; RFC 0002
§4.4 and §4.5; 2397-C07. Clauses: ISO 32000-2 §7.5.2, §7.5.4, §7.6.4.1 and §7.6.5.1.

## What the corpora's defeated conversions were

ADR 6253's run over `doc/corpora` and `doc/veraPDF-corpus` left conversions at RFC 0002 §4.4's
status 2, the file defeating the run: the sixteen sources ADR 5821 named, at each of the six
targets. Each was read again on this base, through `quorra-transform archive --report=json`.
Every one stops where `pdf_syntax::Document::open_with_password` stops, before the converter reads
anything. None panicked, none ran out of a budget, and none was an output the converter wrote and
could not read back, so this round found no converter defect behind them.

| cause | sources | what the file is |
|---|---|---|
| §7.6.4.1, a user password that is not empty | 10 | iBooks Author and OpenOffice exports, `encryption_openpassword.pdf`, PDFBox's `PasswordSample-*` and `sign_me_protected.pdf` |
| §7.6.5.1, encrypted to recipients | 4 | PDFBox's `AES*ExposedMeta.pdf` and `AESkeylength*.pdf` |
| §7.5.2, no header | 1 | `jhove-errors/PDF-HUL-137`: a macOS AppleDouble resource fork named `.pdf` |
| §7.5.4, no cross-reference and no object | 1 | `minimal_test.pdf`: `%PDF-1.4`, `%%EOF`, and nothing between |

Each is a file no reader opens without something the run was not given: a password, a
certificate, or a document at all. None is a `pdf-syntax` repair, because there is no damaged
structure for a repair to recover.

## The decision

**The status stays 2.** RFC 0002 §4.4 keeps 4 for this program declining a well-formed request,
and ADR 0852 §4 placed exactly these refusals, the password ones and an encryption this tree does
not open, on the 2 side. A password the caller did not supply is not this program declining.

**The report names the cause.** `Report::failure_to_json` gains `error.unopened`, which is
`{"source": n, "because": "<name>"}` where the failure is a source that did not open, and `null`
for every other failure. `pdf_transform::Unopened` holds the names. They are
`password-required`, `certificate-required`, `certificate-unusable`,
`encryption-not-implemented`, `not-a-pdf`, `no-cross-reference`, `over-budget` and `malformed`.
`Refusal::unopened` maps `pdf-syntax`'s error to one. Before this, the only place the cause
appeared was the sentence on standard error, and a ranking had to parse prose to sort the
defeated conversions by remedy. That is what RFC 0002 §4.4 exists to spare a script. The four
causes are now each a named refusal the report states. A ranking reads `because` and leaves
nothing as merely "defeated".

`SyntaxError` is `#[non_exhaustive]`, so its unnamed members fall to `malformed`. A variant gains
its own name when a run finds a source stopped on it.

## Consequences

- `quorra-transform/tests/verbs.rs` (`a_source_that_does_not_open_is_named_by_its_cause`) holds
  each of the four causes, each on its source reduced. The password case reads `doc/pdf.js`'s
  `issue21579.pdf` and is skipped where that submodule is absent.
- A ranking of a later run reads `error.unopened.because` from each status-2 report, so a source
  moving between causes, or a status 2 that is *not* unopened, shows as itself.
- The converter's crate is unchanged. The report's shape belongs to the seam, `pdf-transform`, and
  its one caller is the program.
