# Q2257 — May a run with no profile carry a custom document information key into the packet?

Source: round 2756 (ADR 6253); `doc/questions/A779`, ADR 1269, ADR 2680.
Status: **open** — answered when `A2257-may-a-run-with-no-profile-carry-a-custom-document-information-key-into-the-packet.md` exists beside this file.

## What was found

`file-structure/document-information-dictionary-holds-only-a-modification-date` (ISO 19005-4
section 6.1.3) is the largest outright class at part 4 that a profile can answer. Re-ranked on this
base, it stops 29 sources alone at 4 and 4e, every one a real file: eight govdocs1, two
JHOVE, eleven from the PDF Cabinet of Horrors and eight from PDFBox. Each states a key ISO 32000-2 Table 349 does not
define: `SourceModified` (24), `Company` (22), `Comments` (12), `DateCreated`, `DateReviewed`,
`Language`, `Type` (8 each), `Description` (7), and single keys such as `Base Target`. A run with
no profile states `stop` at the row's `unmapped`, so each is refused, `because = declined`.

Under `state-every-loss`, whose row says `unmapped = "carry"` (ADR 2680), 27 of the 29 are written
at 4 and all 27 pass veraPDF 1.30 at `--flavour 4`. Each value is carried unchanged under the
namespace A779 confirmed, `https://github.com/close2/quorra/ns/document-information/1.0/`. The other
two are refused by ADR 2748's ModDate row, not by this one.

## Why it needs the owner

`carry` loses nothing: the value goes into the packet byte for byte, under a local name the key's
bytes can be recovered from. It invents no meaning either, since the namespace states only where
the value came from (ADR 2680, decision 1). But the namespace is this project's choice, not the
standard's. Table 349's NOTEs name no property for these keys, and ISO 19005-4 section 6.7.2 names
no namespace. The decision table admits a rewrite to a run with no profile in only two cases. A
`Mechanical` rewrite loses nothing. A `Stated` one writes an interpretation the standard itself
defines. `carry` is neither, so the converter cannot make it the default by reading a clause. A779
chose the URI for a profile that asks for `carry`. It did not say a run that asked for nothing
should write into it.

## Options

1. **Carry by default at part 4** (recommended). A run with no profile reads `unmapped` as `carry`
   at the two section 6.1.3 rows. A value that cannot be carried as stated keeps today's refusal,
   and the report says why. This moves 27 sources at 4 and 4e. `as-shown`, `as-if-printed` and
   `only-metadata-loss` keep their `discard`, because they authorise that loss explicitly.
2. Keep `stop` as the default. The report already names `carry` as the answer, and the four
   carrying profiles take it.
3. Carry by default, and also name each carried key on the appended statement page. Not
   recommended: the page is for what a conversion lost, and nothing is lost here.

## What the tree does meanwhile

Refuses by name, `because = declined`, with the sentence that names `carry`, `discard` and `stop`.
