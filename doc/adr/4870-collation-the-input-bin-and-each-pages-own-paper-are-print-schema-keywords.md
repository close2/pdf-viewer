# 4870 — Collation, the input bin, and each page's own paper are Print Schema keywords; /PickTrayByPDFSize is a silent job's default

Session 2583. Status: **accepted**. RFC 0017 section 4.2; ADRs 2919, 4339, 4705, 4806, 4869;
ISO 32000-2 §12.2 Table 147.

## Context

RFC 0017 section 4.2 maps `--copies N, --collate` to `DEVMODE`'s `dmCollate`, `--tray NAME/auto` to
`dmDefaultSource` with `auto` as Table 147's `/PickTrayByPDFSize`, and `--paper auto` to
`viewer_host::printing::paper_for_page`. A silent job is spooled under the package's own
`PrintTicket` (Microsoft's Print Schema), not a `DEVMODE`, so each is a keyword there.

Table 147: `/PickTrayByPDFSize` is "A flag specifying whether the PDF page size shall be used to
select the input paper tray. This setting influences only the preset values used to populate the
print dialogue presented by an interactive PDF processor. If PickTrayByPDFSize is true, the check box
in the print dialogue associated with input paper tray shall be checked. This setting has no effect on
operating systems that do not provide the ability to pick the input tray by size. Default value:
implementation dependent". ADR 2919 already reads "pick the tray by size" as "ask for paper of the
page's size, and let the print system find the tray holding it" (`paper_for_page`).

The Print Schema's keyword pages (learn.microsoft.com, `printdocs/`): `JobCollateAllDocuments` and
`DocumentCollate`, options `psk:Collated` and `psk:Uncollated`, "mutually exclusive"; `JobInputBin`,
`DocumentInputBin` and `PageInputBin`, options `psk:AutoSelect` ("Device will automatically choose
best option based on configuration"), `psk:Manual`, `psk:Cassette`, `psk:Tractor`,
`psk:AutoSheetFeeder`, and "Both should not be specified simultaneously"; `PageMediaSize` is
page-scoped, a named option or `psk:CustomMediaSize` whose `MediaSizeWidth`/`MediaSizeHeight` refer
to the parameters `psk:PageMediaSizeMediaSizeWidth`/`Height`, in microns; and "per page settings in a
Page Level ticket override the identical per page settings in a Document or Job Level ticket".

## Decision

1. `--collate` writes `JobCollateAllDocuments` `Collated` into the job's ticket, and seeds the
   dialog's collation under `--choose`. No entry of Table 147 states a collation.
2. `--tray auto|manual|cassette|tractor|sheet-feeder` writes `JobInputBin` with the option of that
   name. A printer's own bins ("Tray 2") are named only in its `PrintCapabilities`, which this tree
   does not read; a `--tray NAME` for them is left for the round that reads capabilities.
3. `--paper=auto` and `--tray auto` are one request: each page is a sheet of its own paper
   (`paper_for_page`, turned as the page is), whose own page ticket states `PageMediaSize` — the
   named size where the sheet is one of the six, portrait, within half a point, else
   `CustomMediaSize` with the sheet's width and height in microns, set by `ParameterInit` as
   `JobCopiesAllDocuments` is — under the job's `JobInputBin` `AutoSelect`. A page ticket may now
   carry both the paper and ADR 4705's device profile, and the reader accepts the paper beside it.
   Neither takes a named `--paper`, nor `--n-up` (ADR 4869 point 5): usage, status 2.
4. **Table 147 is a default, never a refusal.** A silent job that names neither a paper nor a tray
   takes the document's `/PickTrayByPDFSize true` as `--paper=auto`, and says "(Table 147)"; any
   `--paper` or `--tray` overrides it. Under `--choose`, `PrintDlgEx` has no box the entry could
   preset, so only the reader's own option asks for each page's paper.

## Consequences

`Ticket` gains `collate` and `tray`, and `Paper` its size in points (ISO 216's A sizes in
millimetres, ANSI's in inches). The custom-size form is the Print Schema's `ParameterInit`, which no
page of the keyword reference shows for this parameter; the Windows CI loop's run of `--paper=auto`
to "Microsoft Print to PDF" is the reading of it. Tests: `ticket.rs`'s keyword test, `package_parts.rs`
`a_sheet_by_its_pages_size_asks_for_that_paper_in_its_own_ticket`, and `print-windows`'
`tests/placement.rs` for the job's keywords and the document's default.
