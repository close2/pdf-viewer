# 4337 — A printed page holds every annotation its flags print, or names the one it could not

Session 2504. Status: **accepted** — it states what every print route owes, and it binds the routes of
RFC 0017 and the windows that print today (RFC 0004). Context: the owner's words of 2026-12-03,
quoted in RFC 0017 §0; ADRs 1179 and 1180 (print intent); ADR 0934 (`/FixedPrint`); §6.3.2.2's
third obligation of a rendering processor, as `CLAUDE.md` ranks it.

## Context

The owner, 2026-12-03: "we have had one viewer (an older pdfium) which just omitted text of input
fields. something like this should never happen. be extra careful that what we print is correct."
That defect class is real and recorded: pdfium issue 932, "Filled forms are printed blank" (opened
2017-11-07, closed WontFix 2020-09-24), where the reporter traced the blank fields to a render call
that left widget annotations out of the page; Mozilla bug 1715476 (pdf.js, 2021), where an unmodified
field's value did not print; KDE bug 343834 (Okular), where choice fields' values are missing from
print. Each one is a printed page that had a second, weaker path from the screen's. A silent printer
with no window makes the failure worse, because nobody sees the screen to compare.

## Decision

1. **One interpretation.** A printed page is `viewer_core`'s `Query::PrintPage`: the same
   `open::interpret` the screen calls, under `optional_content::Purpose::Print`. No print route,
   GDI, XPS, a raw PDL or the spool, may build its page from anything else. A route that wants a
   different shape of output (bands, tiles, a vector rendering) takes it from that display list.
2. **Which annotations print is Table 167's, read for print.** Bit 2 Hidden: "If set, do not render
   the annotation", in every purpose. Bit 3 Print: "If set, print the annotation when the page is
   printed unless the Hidden flag is also set. If clear, never print the annotation, regardless of
   whether it is rendered on the screen. If the annotation does not contain any appearance streams
   this flag shall be ignored." Bit 6 NoView: "The annotation may be printed (depending on the
   setting of the Print flag)". Bit 1 Invisible on a non-standard subtype: "do not print it even if
   the Print flag is set". This is `annotation::displayed` today, and it is kept.
3. **Which appearance prints is the normal one.** §12.5.5's `/N`, in the state `/AS` names. A
   pointer's down or rollover state never reaches paper, whatever the window was showing.
4. **An annotation with no appearance stream is constructed**, by the same `appearance::construct`
   the screen uses, for every subtype that construction covers. **A subtype it cannot construct is
   named, never dropped in silence**: `Decision::Unsupported` carries the subtype and the reason, and
   on the print path that sentence gains the page number and the object number, so a person can find
   the mark that is missing. A partly drawn annotation (`Decision::Draw { owed: Some(..) }`) is
   named the same way.
5. **What "named" does to the job is the reader's.** A print route counts the named losses before
   the first sheet is spooled. With none, it prints. With one or more, the four levels of
   `CLAUDE.md`'s restriction rule decide: `off` prints and logs, `warn` prints and says so on the
   exit code and status line, `ask` asks in the dialog mode and refuses in the silent mode (a silent
   job cannot ask), `on` refuses. The default for a silent job is **refuse**, because a silent
   printer that prints a page missing a mark has done the pdfium defect again with a log line beside
   it. RFC 0017 §4.5 gives the exit status.

## Consequences

- The losses are counted from interpretation's reports and not from pixels, so counting costs no
  raster, and it happens before the job reaches the spooler. A job is refused whole or printed
  whole; no half job is left in a queue.
- Popups (Table 186), which have no page appearance, are not a loss. A `Screen` with no `/AP` is not
  a loss either (the erratum `annotation.rs` cites). Both are listed as such in RFC 0017 §0.
- ADR 4340 is the gate that holds this.
