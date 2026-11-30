# 3918 — Page one affords XFA's merge, and reading the resource runs beside the device's bring-up

Session 2304. Status: **accepted** as the launch path's plan for a generated page one. Nothing is
wired in this round.

**Superseded in its two launch claims by ADR 4099**, which measured the read in the launch gate's units, cold and
beside the bring-up in one run.

Context: `doc/todo/78` sections 2, 5 and 6, ADR 3917 (the merge), ADR 2837 (the census's method),
`CLAUDE.md` principle 2 (*nothing eager*; device bring-up is on time-to-first-page by choice).

## The measurement

`crates/pdf-model/examples/xfa_merge_cost.rs` puts the merge beside the page one this program
shows today for the same document: the producer's own page, opened and interpreted. It was run over
the 64 documents with the `/NeedsRendering` flag that `doc/todo/78` section 1 holds or fetched, and
62 of them read. The table is `doc/todo/78` section 6. In milliseconds, median and then worst:

- today's page one, opened and interpreted: 1.17 and 2.62;
- `xfa::merged` (decoding, parsing, reading the template, merging): 6.97 and 53.07;
- `FormDom::merge` alone: 0.10 and 6.17;
- peak memory above the open: 2.90 and 3.39 MiB for page one, 4.16 and 26.29 MiB for the merge.

## The decision

- **The merge is not the cost.** At 0.1 ms median it sits on page one's path with no further
  argument.
- **Reading the resource is the cost, and page one cannot defer it.** XFA 3.3 merges the whole
  template with the whole data before the layout starts at the first content area (pages 181 and
  288). Up to 53 ms is about what `CLAUDE.md` already allows device bring-up, so a generated page
  one starts the read and the merge on a worker thread at the open of a `/NeedsRendering`
  document, running beside the bring-up and not in series with it. The launch path defers
  everything else: `config`, `localeSet`, pictures, validations, calculations, the `datasets`
  writer, and every page after the first content area.
- **A document without the flag pays nothing.** `stated` is a catalog lookup and decodes no
  stream, and that stays the only XFA work on the launch path of any other document.
- **This price leaves out the layout and the scripts.** `doc/todo/78` section 2 says page one needs
  both, and each is measured the same way, against the same column, in the round that builds it.
  If either one moves page one past the launch band, that is the place to say so. The verdict on
  the merge does not settle it.

## Why measured on this sample

Every real dynamic form held is in it, and so is pdf.js's whole XFA set. The world's share of such
forms is small (one in about 22 000 of a web crawl, `doc/todo/78` section 1). So the worst case
matters more than the median: the Canadian immigration forms and DHL's shipment form are the
documents a person opens.
