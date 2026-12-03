# RFC 0017 — A windowless printer for Windows: the oracle's page, compressed, and checked before it is sent

Status: **proposed** (questions in section 9; `doc/questions/Q1762` asks them).

Round: 2504, commissioned by the owner on 2026-12-03.
Companions:
- RFC 0004, print and preview. Its print intent, Route B and DPI policy are what this RFC carries
  to Windows.
- RFC 0009 §2.7–2.8, the spool and IPP submission.
- RFC 0010, the Windows host and the C ABI.
- RFC 0011, XFA's layout.

Decisions taken with it: ADRs 4337 to 4340, on what a printed page holds and how that is proven.

**Registers.** This RFC uses three kinds of evidence:
- Bug trackers, forums and Microsoft's documentation say how print *systems* behave: spool sizes,
  which API takes what.
- The measurements in section 2 are this VM's, made with the installed Ghostscript 10.05.1 and
  poppler 25.03.0.
- What a printed page *shows* is the specification's alone (principle 5). Nothing here takes
  another renderer's output as a target.

## 0. The constraint that comes first: what is printed is correct

The owner, 2026-12-03, verbatim: "very important: we have had one viewer (an older pdfium) which
just omitted text of input fields. something like this should never happen. be extra careful that
what we print is correct. you will probably need ADRs for how to handle annotations..."

**The defect is on record.** The other reports below have the same shape.

- **pdfium issue 932**, "Filled forms are printed blank" (<https://bugs.chromium.org/p/pdfium/issues/detail?id=932>,
  read through its mirror <https://groups.google.com/g/pdfium-bugs/c/2YH7j6o45VU>). Opened 2017-11-07,
  closed WontFix 2020-09-24. The reporter traced it to a render call that passed `false` for
  widget annotations, so the page was drawn without its fields. Flattening first did not help a
  second user. A maintainer could not reproduce it on Chrome 85.
- **Mozilla bug 1715476** (<https://bugzilla.mozilla.org/show_bug.cgi?id=1715476>, pdf.js, 2021).
  An unmodified field's value was missing from the printed page. It was closed as a duplicate of
  bug 1773680.
- **KDE bug 343834** (<https://bugs.kde.org/show_bug.cgi?id=343834>, Okular). Choice fields' values
  are missing from print. It was still confirmed in 2025.

Each of the three is a printed page reached by a second, weaker path than the screen's. A windowless
printer is the case where nobody would notice, because there is no screen to compare with. So the
four ADRs come before any route:

| ADR | rule |
|---|---|
| 4337 | Table 167's flags read for print. Normal appearance. An annotation with no appearance is constructed, or **named with page and object number**. Named losses go through the reader's four levels, and **a silent job refuses by default**. |
| 4338 | A field prints its **current** value, unsaved edits included. A stored `/V` whose appearance shows no text is **repaired from `/V` and the repair is named**. A construction that loses characters is a loss. A dynamic XFA form is a loss until RFC 0011's layout exists. |
| 4339 | **One interpretation.** The library asks `viewer_core`'s `Query::PrintPage` under `Purpose::Print`, exactly as the windows do. Table 147's print entries are a silent job's defaults. `render-cpu` draws. No transport adds a mark. |
| 4340 | **Four checks.** (1) Every field value reaches the print display list, checked before spooling on every job. (2) Clause-derived fixtures, pdfium 932's shape among them. (3) Each route's bytes are decoded and compared with the oracle. (4) A corpus walk whose unnamed-loss figure must be zero. |

What is built today, from a census of the tree:
- `Purpose::Print` and `Query::PrintPage` go through the screen's `open::interpret`.
- `annotation::displayed` applies Table 167.
- Construction covers the standard subtypes. Stamp, Caret, Redact, PrinterMark, TrapNet, 3D and
  Watermark without `/AP` are refused with a reason.
- Fields are drawn from `ViewState` values. `variable_text::Owed` names every shortfall.

What is owed:
- page and object numbers in the loss sentences;
- ADR 4338 point 3's repair;
- the silent-default refusal;
- ADR 4340's four checks. **No test today prints a page holding a typed field value**, so check
  1 and its fixtures come first in section 6;
- possibly the display list's per-annotation provenance, which check 1 needs. Phase 1 measures
  whether the list already carries it.

## 1. Motivation

The owner, 2026-12-03, verbatim: "I want a tool (probably both a library and an exe) which allows
printing of PDFs in Windows. Acrobat Reader doesn't allow this without opening a window and
ghostscript sometimes blows up PDFs to huge print jobs, which regularly abort (please search the
internet, it might be a known problem and you can find example documents which blow up. if not,
tell me and I will try to get one). afaik this tool will only be interesting for windows, as all
other is accept PDFs in their printing systems. evaluate if it would make sense to also try to
replace existing code in those printing systems (like being a new cups driver...)"

And, the same day: "if possible let the tool allow both direct printing without any interaction or
with printer selection first".

Windows has no PDF in its print system. An application renders, and GDI or XPS carries the result.
Everything that prints a PDF on Windows without a window has to bring a renderer, and the bytes
that renderer hands the spooler are the job.

## 2. The blow-up, measured

### 2.1 It is a known problem, with a known mechanism

| source | route | what it says |
|---|---|---|
| Ghostscript bug 690595 <https://bugs.ghostscript.com/show_bug.cgi?id=690595> | `mswinpr2` | Spools of gigabytes from PDFs of a few megabytes. The device renders each page at the printer's resolution and depth, and GDI spools the bitmap uncompressed. Artifex's answer is a lower `-r`. |
| Microsoft KB 919543 <https://learn.microsoft.com/en-us/troubleshoot/windows-server/printing/large-emf-spool-file-size-print-document-lots-raster-data> | any GDI raster | GDI does not compress raster in the EMF spool, and doubling the DPI quadruples it. It cites a 1 MB PDF producing a 500 MB EMF. Workaround: "Print directly to the printer". |
| Ghostscript bug 693016 <https://bugs.ghostscript.com/show_bug.cgi?id=693016> | `ps2write`, `pdftops` | Cairo-made pages declare a whole-page transparency group, so every page is rendered to an image. `ps2write`'s default is 720 dpi, giving 15–185 MB from 1.85 MB. |
| Ghostscript bug 707523 <https://bugs.ghostscript.com/show_bug.cgi?id=707523> | `ps2write -r600` after CUPS `pdftopdf` | Transparency forces rasterising: 39 s against 4 s with transparency off. Ken Sharp: PostScript has no transparency model, so an image is the only correct route. |
| Red Hat bug 142253 <https://bugzilla.redhat.com/show_bug.cgi?id=142253> | Ghostscript to PostScript | 2.2 MB became 108 MB, and a 2 MB datasheet became 105 MB. WONTFIX, 2006. |
| Ghostscript bug 690133 <https://bugs.ghostscript.com/show_bug.cgi?id=690133> | a 1200 dpi raster device | A one-page photo PDF filled the disk with temporary files. |
| poppler issue 344 <https://gitlab.freedesktop.org/poppler/poppler/-/issues/344> | `pdftops` | Any transparency rasterises the *whole* page. |
| Adobe forum <https://community.adobe.com/t5/acrobat-reader-discussions/pdf-file-1-39mb-91-pages-spools-to-huge-size-when-trying-to-print/td-p/10744139> | a printer driver | 1.39 MB and 91 pages spooled to about 399 MB. |
| Adobe forum <https://community.adobe.com/t5/acrobat-reader-discussions/pdf-files-size-increasing-in-printer-spooler/td-p/11710492> | a printer driver | 100–400 KB spooled to 16–28 MB. Adobe's reply blames transparency flattening for printer languages without transparency. |
| SumatraPDF documentation <https://www.sumatrapdfreader.org/docs/Printing> | page image through GDI | Says the spool "can be large". A user reports 1 GB by page 3 of a 13-page scan. |

**The mechanism has three causes, and they multiply.** First, a printer language with no
transparency (PostScript, PCL, GDI's own model) forces a raster of the page, and often of the
whole page. Second, the raster is made at the device's full resolution. Third, GDI spools it
uncompressed. The owner's aborting jobs are the product.

### 2.2 Samples

These were found and kept under `~/scratch/print-samples/` only. `SOURCES.md` there lists each one.
**None states a licence**, so none is committed and each is linked from here.

| sample | URL | reported |
|---|---|---|
| `ausgabe1-evince.pdf`, 1.85 MB, 46 pages | <https://bugs.ghostscript.com/attachment.cgi?id=8557> (bug 693016) | Whole-page transparency groups: 15–185 MB of PostScript. |
| `eog-1200dpi.pdf`, 5.78 MB, 1 page | <https://bugs.ghostscript.com/attachment.cgi?id=4539> (bug 690133) | Temporary files fill the disk at 1200 dpi. It is also in the tika corpus. |
| `price.pdf`, 430 KB, 4 pages (inside a gzipped tar) | <https://bugs.ghostscript.com/attachment.cgi?id=25292> (bug 707523) | Transparency rasterised, 10× slower. |
| `SampleTransparent.pdf`, 86 KB, 1 page | <https://sourceforge.net/projects/cupsdriverkodak/files/SampleTransparent.pdf/download> | Transparent image over text, through the CUPS raster path. |

No public sample was found for the gigabyte GDI spools of bug 690595, the KB and the Adobe threads.
Their reporters attached none. **Section 2.3 reproduces that route's size by arithmetic, so the owner's
sample is wanted as a confirmation, not as the evidence.** `doc/questions/Q1762` question 6 asks for
one of the documents that actually aborted.

### 2.3 The bytes each route would send

Each figure is megabytes for the whole document. They come from
`/home/quorra/scratch/agent/r2504/measure/measure.sh` and `bands.py`, run on 2026-12-03. The
corpus rows are tika-corpus files and the Ghent Output Suite V5.0's test pages. The columns:
- *pdfwrite*: PDF rewritten, the vector baseline.
- *ps2write*, *pdftops*: PostScript, Ghostscript's and poppler's.
- *xpswrite*: Ghostscript's XPS.
- *pxlcolor/pxlmono 600*: PCL XL at 600 dpi.
- *DIB 300/600*: a 24-bit uncompressed bitmap per page, rows padded to four bytes. This is
  `mswinpr2`'s spool, computed from the page sizes.
- *GDI bands*: the same at 300 dpi, sent in 64-row bands with all-white bands skipped and grey
  bands at 8 bits. This is the best an uncompressed GDI route can do.
- *PCLm* and *PWG*: compressed raster, Flate strips and PackBits rows.
- *zlib bands*: 24-bit 300 dpi bands, zlib level 6. This is the size of a PNG-band route.

The commands, so that the table can be made again without the scripts:
- every Ghostscript column is `gs -q -dSAFER -dBATCH -dNOPAUSE -sDEVICE=<device> [-r<dpi>] -o <out>
  <file>`, with `pdfwrite`, `ps2write` and `xpswrite` at their default resolutions, and `pxlcolor`,
  `pxlmono`, `pclm` and `pwgraster` at the column's resolution;
- *pdftops* is `pdftops -level3 <file> <out>`;
- the DIB columns sum `ceil(3w/4)·4·h` over `pdfinfo`'s page sizes at the column's resolution;
- *GDI bands* and *zlib bands* read `gs -sDEVICE=ppmraw -r300 -o -` in bands of 64 rows.

The rasters here are Ghostscript's. They stand in for this tree's raster of the same page at the
same size, which is what matters to a byte count.

| sample | pages | input | pdfwrite | ps2write | pdftops | xpswrite | pxlcolor 600 | pxlmono 600 | DIB 300 | DIB 600 | GDI bands 300 | PCLm 300 | PWG 300 | PWG 600 | zlib bands 300 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ausgabe1-evince | 46 | 1.9 | 1.6 | 182.3 | 23.6 | 14.8 | 258.8 | 97.8 | 1200.6 | 4803.6 | 591.1 | 25.3 | 6.7 | 22.0 | 21.3 |
| SampleTransparent | 1 | 0.09 | 0.05 | 9.9 | 1.2 | 0.2 | 12.7 | 3.0 | 26.1 | 104.4 | 8.1 | 1.0 | 0.07 | 0.2 | 0.9 |
| price (707523) | 4 | 0.4 | 0.2 | 5.5 | 3.0 | 7.9 | 9.9 | 6.5 | 104.5 | 417.7 | 49.3 | 2.1 | 1.2 | 4.2 | 1.7 |
| eog (690133) | 1 | 5.8 | 0.1 | 16.1 | 15.6 | 41.8 | 77.8 | 15.0 | 26.1 | 104.4 | 23.3 | 7.1 | 0.2 | 0.6 | 6.8 |
| GWG ALL X4 | 6 | 15.5 | 10.6 | 39.4 | 11.8 | 1.0 | 95.2 | 13.6 | 147.1 | 588.6 | 118.4 | 5.0 | 1.4 | 4.1 | 4.5 |
| GWG CMYK X4 | 3 | 4.3 | 1.3 | 17.1 | 7.9 | 0.5 | 43.6 | 6.5 | 73.5 | 294.3 | 59.8 | 2.2 | 0.7 | 2.1 | 2.0 |
| GWG ICC-CMS X4 | 2 | 11.9 | 8.6 | 14.0 | 4.0 | 0.3 | 32.1 | 4.4 | 49.0 | 196.2 | 39.4 | 1.8 | 0.4 | 1.3 | 1.7 |
| GWG SPOT X4 | 1 | 3.0 | 0.8 | 8.6 | 3.0 | 0.2 | 19.6 | 2.7 | 24.5 | 98.1 | 19.2 | 1.0 | 0.3 | 0.7 | 0.9 |
| LIBRE_OFFICE-86155 | 4 | 1.3 | 0.5 | 28.1 | 4.6 | 0.8 | 191.2 | 7.1 | 104.4 | 417.5 | 75.4 | 2.1 | 0.4 | 1.1 | 1.7 |
| LIBRE_OFFICE-122447 | 13 | 1.2 | 1.2 | 13.5 | 2.7 | 28.0 | 18.8 | 10.4 | 339.3 | 1357.0 | 113.5 | 10.2 | 2.6 | 8.9 | 9.1 |
| REDHAT-1284092 | 4 | 1.1 | 0.5 | 24.0 | 2.8 | 0.5 | 33.8 | 8.4 | 101.0 | 403.9 | 32.8 | 2.9 | 0.2 | 0.7 | 2.5 |
| MOZILLA-1024766 | 6 | 1.1 | 0.7 | 3.2 | 0.6 | 0.6 | 22.6 | 1.6 | 16.7 | 66.9 | 16.0 | 0.4 | 0.1 | 0.3 | 0.3 |
| MOZILLA-549234 | 1 | 1.3 | 1.0 | 3.1 | 3.3 | 164.7 | 0.8 | 0.8 | 23.9 | 95.7 | 11.4 | 0.2 | 0.07 | 0.2 | 0.09 |
| PDFBOX-4690 | 25 | 1.2 | 1.1 | 3.8 | 4.7 | 35.6 | 26.9 | 26.5 | 449.8 | 1798.9 | 140.8 | 6.2 | 4.3 | 14.0 | 4.5 |
| poppler-88151 | 30 | 1.3 | 0.5 | 69.9 | 17.7 | 2.3 | 184.5 | 29.1 | 783.0 | 3132.4 | 428.6 | 7.0 | 4.9 | 14.7 | 6.2 |

One corpus file, `PDFBOX-3233-0.pdf`, is left out. Ghostscript drew its four pages white, so its
raster figures measure nothing.

What the table says:

- **The `mswinpr2` route is the gigabytes.** 46 pages of `ausgabe1-evince` are 1.2 GB at 300 dpi and
  4.8 GB at 600, about 2 500 times the file. Thirty pages of `poppler-88151` are 3.1 GB at 600.
  Skipping white bands and sending grey at 8 bits halves this at best (591 MB). **An uncompressed GDI
  raster is not a route, at any resolution a printer deserves.**
- **The PostScript and PCL XL routes are tens to hundreds of times the file.** `SampleTransparent` is
  ×110 through `ps2write`, and `LIBRE_OFFICE-86155` is ×147 through `pxlcolor`. Poppler's `pdftops`
  is consistently smaller than Ghostscript's `ps2write`, ×5–×12 against ×22–×110. This matches bug
  693016's 300 against 720 dpi.
- **A compressed raster of the whole page at 300 dpi is 1–13 times the file.** PWG at 300 dpi is the
  smallest raster in every row: 6.7 MB for 46 pages. A zlib (PNG) band route is 21 MB. These are the
  sizes of the oracle's page, *with nothing flattened by anybody else*. They are smaller than every
  PostScript and PCL XL route on every transparency sample.
- The vector XPS and PDF baselines are small when they work. Ghostscript's `xpswrite` blew up once
  (165 MB from 1.3 MB). That is Ghostscript's XPS writer and not XPS. Section 3.5 says why this tree
  would not take a vector route first anyway.

## 3. Windows print routes, priced

### 3.1 GDI, raster (`StartDoc`, `StretchDIBits` per band)

- **Coverage**: every queue, including every v3 driver.
- **Fidelity**: the oracle's raster, exactly.
- **Spool size**: the *DIB* and *GDI bands* columns, unless the driver takes a compressed image.
  `StretchDIBits` accepts `BI_PNG` and `BI_JPEG` when the driver says so. Microsoft's page: "applications must call the CHECKJPEGFORMAT or CHECKPNGFORMAT escape to verify that the printer recognizes the JPEG or PNG image", and a driver that cannot takes the call as a failure
  (<https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-stretchdibits>). With PNG
  the spool is the *zlib bands* column. Without it, it is hundreds of megabytes.
- **Price**: the `unsafe` Win32 surface (section 4.4), and a spool-size prediction that has to be
  made before spooling (section 4.2's `--max-spool`).

### 3.2 GDI, vector (paths, text and images as EMF records)

- **Coverage**: every queue.
- **Fidelity**: it **cannot carry** this tree's imaging model. GDI has no blend modes, no soft
  masks and no shading types 4–7, and its alpha is `AlphaBlend` of bitmaps. Text needs installed
  fonts or becomes paths. Every page with transparency becomes vector plus raster islands, and the
  islands are uncompressed again.
- It is the route that makes a page differ from the oracle's, which ADR 4339 point 3 forbids as a
  default. **Not proposed.**

### 3.3 XPS through the Print Document Package API

- **Status**: `IPrintDocumentPackageTargetFactory::CreateDocumentPackageTargetForPrintJob`, Windows
  8 and later, carries no deprecation note
  (<https://learn.microsoft.com/en-us/windows/win32/api/documenttarget/nf-documenttarget-iprintdocumentpackagetargetfactory-createdocumentpackagetargetforprintjob>).
  The older XPS Print API is deprecated: "Client applications should use the Print Document Package
  API instead" (<https://learn.microsoft.com/en-us/windows/win32/printdocs/xpsprint-functions>).
- **What it sends**: an XPS package whose fixed pages each hold the oracle's raster as one or more
  **PNG** image resources, which is lossless. The spool is the *zlib bands* column: 21 MB for
  `ausgabe1-evince`, against 1.2 GB through `mswinpr2`.
- **Coverage**: an XPS queue keeps the package. That means a v4 driver, an XPSDrv v3 driver and
  the Microsoft IPP Class Driver. Microsoft: in protected print mode "Driverless printing supports a limited number of PDLs based on public standards such as PWG Raster and PDF", with "Client-side rendering", and "Most print jobs in Windows today involve some XPS conversion"
  (<https://learn.microsoft.com/en-us/windows/modern-print/windows-protected-print-mode/more-information-on-windows-protected-print-mode-for-enterprises-and-developers>).
  So on a driverless queue the class driver converts our XPS raster pages to PWG Raster or PDF. That
  is a re-encoding of our raster, not a re-rendering.
- **A v3 GDI queue is the open question.** The spooler converts XPS to GDI through its XPS-to-GDI
  conversion module (<https://learn.microsoft.com/en-us/windows-hardware/drivers/print/windows-print-path-overview>,
  read through a search summary only). Whether the PNG survives that conversion, or is expanded
  into an uncompressed DIB, is **not known, and has to be measured on Windows** (Q1762 question 2).
- **The XPS imaging model is not needed**, because the page is a raster. Whether XPS could carry
  PDF's blend modes is not settled here. A search summary says it has opacity and opacity masks
  and no blend modes. That is unverified against ECMA-388, and it matters only to section 3.5.

### 3.4 Raw bytes past the driver (`StartDocPrinter` with `RAW`, `WritePrinter`)

- **What it is**: the bytes of a page description language we write go to the queue unchanged.
  That means PWG Raster, the spool PDF (`viewer_host::spool`) or PCLm-shaped raster.
- **Coverage is narrow, and Microsoft says so**: "V4 drivers are XPS-based drivers. RAW databases aren't compatible", "XPS_PASS has replaced RAW for v4 drivers"
  (<https://learn.microsoft.com/en-us/previous-versions/troubleshoot/windows/win32/v4-print-driver-raw-mode-pcl-postscript>,
  archived). On a v3 queue the spooler does not say which language the printer behind it speaks.
- **Not proposed as a default.** It stays on the map for one case: the reader names the language,
  `--route raw --pdl pwg`, for a queue they know.

### 3.5 Vector routes (XPS vector, PostScript, PCL)

All of them re-express the display list in another imaging model.
- PostScript has no transparency, so transparent pages rasterise anyway (bug 707523).
- PCL XL has none either.
- XPS vector is the best candidate, with its blend-mode coverage unverified.

ADR 4339 point 3 admits a vector route only page by page, where ADR 4340's check 3 shows it equal to
the oracle. **Phase 5** measures whether that admits enough pages to be worth having. Until then
the job is raster.

### 3.6 Past the Windows queue: IPP straight to the printer

`viewer_host::print_submission` already submits over IPP with the `ipp` crate. An IPP Everywhere
printer must take PWG Raster and should take PDF (<https://pwg.org/ipp/everywhere.html>). Sending
the oracle's PWG Raster to the printer's own URI gives the *PWG* column, the smallest raster in the
table, and no driver touches it.
- **Price**: the job never appears in Windows' queue, a print server is bypassed, and a printer
  without IPP is unreachable.
- It is **an option** (`--route ipp --uri ipp://…`), not the default.

### 3.7 The PDF itself to the printer (RFC 0004's Route A)

The printer's interpreter draws the page. That printer's reading of a page is what RFC 0004 §3
declined, and ADR 4339 point 3 declines it here too. **Not proposed.**

### 3.8 The proposal

**Every route draws the oracle's raster at the printer's resolution, clamped to RFC 0004's
150–600 dpi, in bands. The transport depends on the queue.**

| queue | transport | spool, `ausgabe1-evince` at 300 dpi |
|---|---|---|
| XPS-based (v4, XPSDrv, IPP Class Driver), from `GetPrinterDriver`'s `PRINTER_DRIVER_XPS` | XPS package of PNG bands, Print Document Package API | ≈ 21 MB |
| v3 GDI, `CHECKPNGFORMAT` true | `StretchDIBits` with `BI_PNG` bands | ≈ 21 MB |
| v3 GDI, no PNG | the XPS package as well, *if* phase 2 measures that the conversion keeps it compressed; otherwise uncompressed bands with white skipped and grey at 8 bits, **and the predicted spool is checked against a budget before anything is sent** | ≈ 21 MB, or 591 MB against a budget |
| `--route ipp` | PWG Raster to the printer's URI | ≈ 6.7 MB |
| `--route raw --pdl pwg/pdf` | the reader's named language through `WritePrinter` | 6.7 MB, or the spool PDF |

The budget is the owner's "regularly abort", turned into a rule. A job whose predicted spool passes
`--max-spool` (default 512 MB, Q1762 question 1) is not started. It is reported with the
prediction, and with the resolution at which it would fit.

## 4. The library and the executable

### 4.1 Crates

- **`print-job`**: platform-neutral, `#![forbid(unsafe_code)]`. It does the following:
  - opens a document as `viewer_core` does (ADR 4339);
  - plans the sheets from `viewer_host::printing` (placement, n-up, Table 147's defaults);
  - collects the losses (ADRs 4337, 4338) and runs check 1 (ADR 4340);
  - renders each sheet in bands with `render-cpu`;
  - encodes PNG bands (the workspace's `png`), PWG Raster (PWG 5102.4: a header and PackBits-style
    rows, hand-written), and the XPS package (OPC zip parts, stored or deflated);
  - holds the spool PDF, which stays in `viewer_host::spool`.

  Everything here is testable on Linux. **No PDF byte crosses into `print-windows`.**
- **`print-windows`**: the one crate with `unsafe`. Its calls are winspool (`EnumPrinters`,
  `GetDefaultPrinter`, `GetPrinterDriver`, `DocumentProperties`, `StartDocPrinter`/`WritePrinter`),
  GDI (`CreateDC`, `StartDoc`, `StretchDIBits`, `ExtEscape`), comdlg32 (`PrintDlgEx`), and the Print
  Document Package API's COM, through Microsoft's `windows` crate. Every call there is an `unsafe fn`.
  - It follows `viewer-ffi`'s pattern: one `abi`-style module, an `unsafe_position` test that
    counts its tokens, and only rasters, sizes and settings in its signature.
  - On non-Windows targets it compiles to a stub, so the workspace builds and lints everywhere.
- **`quorra-print`**: the executable, in `print-windows`'s `src/bin/`.
- **The C ABI**: `quorra_print_*` in `viewer-ffi`'s header and library, under `QUORRA_ABI_VERSION`.
  RFC 0010's .NET host then prints through the same code, and a C caller links one DLL. It keeps
  ADR 0247's shape:
  - one function per setting;
  - an owned job handle;
  - losses read as an owned batch (`quorra_print_losses`, `_count`, `_at`, `_free`);
  - no callbacks;
  - progress by polling `quorra_print_job_progress`.

  The sequence is:
  1. `quorra_print_job_open(path_utf8, password_utf8)`;
  2. `quorra_print_job_set_printer`, `_copies`, `_duplex`, `_pages`, `_paper`, `_scaling`,
     `_tray`, `_dpi`, `_route`, `_max_spool` and `_restrictions`;
  3. `quorra_print_job_choose_printer` for the dialog mode;
  4. `quorra_print_job_run`, which returns a status code equal to the CLI's exit status;
  5. `quorra_print_job_free`.

### 4.2 The command line

`quorra-print [options] FILE.pdf…`, with no window, ever, except the system's dialog under `--choose`.

| option | meaning |
|---|---|
| `--printer NAME` / default printer | `GetDefaultPrinter` when absent |
| `--choose` | the dialog mode, section 4.3 |
| `--copies N`, `--collate` | `DEVMODE`'s `dmCopies`/`dmCollate` (Table 147 `NumCopies` when absent) |
| `--duplex none/long/short` | `dmDuplex` (Table 147 `Duplex`) |
| `--pages 1-3,7` | (Table 147 `PrintPageRange`) |
| `--paper A4/Letter/…/auto` | `dmPaperSize`; `auto` is `viewer_host::printing::paper_for_page` |
| `--tray NAME/auto` | `dmDefaultSource`; `auto` is Table 147 `PickTrayByPDFSize` |
| `--scale fit/actual/shrink`, `--n-up 1/2/4` | `viewer_host::printing::Scaling`, `PagesPerSheet` (Table 147 `PrintScaling`) |
| `--dpi N` | otherwise the printer's, clamped 150–600 |
| `--route auto/xps/gdi/ipp/raw` and `--uri`, `--pdl` | section 3.8 |
| `--max-spool SIZE` | section 3.8 |
| `--restrictions off/warn/ask/on` | the reader's level for Table 22 bits 3 and 12 *and* for ADR 4337's losses; `ask` refuses without `--choose` |
| `--password-stdin` | §7.6's user password, never on the command line |
| `--report json/text` | the job's report on standard output: printer, route, DPI, pages, predicted and sent bytes, every loss and repair by name |
| `--dry-run OUT` | writes the transport's bytes to a file instead of a queue (ADR 4340 check 3 reads it) |

Exit statuses:

| status | meaning |
|---|---|
| 0 | spooled, with no loss |
| 1 | spooled, with warned losses |
| 2 | usage |
| 3 | the document cannot be opened, or the password is wrong |
| 4 | refused by a restriction |
| 5 | refused for losses, each named |
| 6 | the predicted spool passes `--max-spool` |
| 7 | the printer was not found, or refused the job |
| 8 | the dialog was cancelled |

"Spooled" means the spooler took the job. `--wait` polls the job (`GetJob`) until it has printed
or failed, and maps the result onto statuses 0 and 7.

### 4.3 The two modes the owner asked for

- **Silent.** No window and no question. The printer is named or the default, and the settings
  come from options, else from Table 147, else from the queue's `DEVMODE`. A loss cannot be asked
  about, so the reader's level decides it, and `ask` refuses (ADR 4337 point 5). **Price**:
  nothing beyond section 4.1.
- **Printer selection first (`--choose`).** The system's own print dialog, **`PrintDlgEx`**, and
  then the silent path with what it returned. The dialog returns `DEVMODE`, `DEVNAMES`, page ranges
  and copies (<https://learn.microsoft.com/en-us/windows/win32/api/commdlg/ns-commdlg-printdlgexa>).
  - Its owner "must be a valid window handle; it cannot be NULL". So the executable creates one
    top-level window that is never shown, and it owns nothing but the dialog. The only thing on
    the screen is the system's dialog. This is the one place a Windows API forces a window, and
    the window has no content.
  - `PD_USEDEVMODECOPIESANDCOLLATE` is set so that the driver does copies. The page says
    otherwise "you must ignore the value of nCopies".
  - Losses found before the dialog are shown in the job's report. At `ask` they become a system
    `TaskDialog` question after the dialog. That is a second system window, still not ours.
  - **Price**: comdlg32 and user32 calls in `print-windows`, about a day of work. It carries
    `PrintDlgEx`'s own look, which is the Windows 7-era dialog.
- **Rejected for now**: `IPrintManagerInterop::ShowPrintUIForWindowAsync`, the modern dialog. It
  needs an `HWND` too
  (<https://learn.microsoft.com/en-us/windows/win32/api/printmanagerinterop/nf-printmanagerinterop-iprintmanagerinterop-showprintuiforwindowasync>).
  It drives a WinRT `PrintTask` that asks the application for *preview pages*. That is correct work
  for the WinUI window (RFC 0010), where a preview already exists, and wasted work in a tool
  without a window. `PrintDlg`, which takes a `NULL` owner, is older still and has nothing more to
  offer.

### 4.4 Confinement on Windows

The project's sandbox is seccomp-BPF and Landlock, and on Windows `pdf-sandbox` installs nothing
today (`doc/todo/35`). The library therefore has what `quorra.exe` has:
- decoders in the worker process;
- the request deadline;
- `MAX_PIXELS`;
- interpretation in-process.

**That is a stated loss, and the executable's report states it on every run**, as `quorra` does.

What Windows offers is known:
- a job object for the memory ceiling (`JOB_OBJECT_LIMIT_PROCESS_MEMORY`);
- AppContainer with no capabilities, which gives no file system and no network;
- a restricted token;
- `PROCESS_MITIGATION_SYSTEM_CALL_DISABLE_POLICY`'s `DisallowWin32kSystemCalls`
  (<https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-process_mitigation_system_call_disable_policy>).

**The printer's shape suits it better than the viewer's.** The renderer needs no GDI and no window.
It reads the document, draws bands and hands back pixels. Only the broker needs win32k and the
spooler. So a confined `print-job` worker can have win32k disabled, which a windowed renderer
cannot. This is phase 4. The `unsafe` process creation lives in `print-windows`, never in a crate
that reads PDF bytes. Principle 3's rule, "Untrusted input never reaches unsafe code", holds: the
broker's `unsafe` sees pixels and settings only.

### 4.5 Building and testing here

| what | where |
|---|---|
| `print-job`, its encoders, ADR 4340 checks 1, 2 and 4, decoded-bytes check 3 for PWG, PNG, XPS and spool PDF | this VM, every round |
| `print-windows` compiled and linted | this VM: `--target x86_64-pc-windows-gnu` with the installed mingw (`x86_64-w64-mingw32-gcc`), and `x86_64-pc-windows-msvc` is installed for `cargo check` |
| running it | **no Wine on this VM** (`which wine` finds nothing, and none is installed). CI's `windows-latest` (already used for the WinUI host) has the built-in "Microsoft Print to PDF" queue. A job printed there is a PDF this tree can read back, which is check 3 on real Windows, with no printer. |
| the C ABI from .NET | `dotnet` SDK 10.0.404 at `/usr/share/dotnet` builds `Quorra.Interop` here. Running it is CI's. |
| real queues: v3 PCL/PostScript, v4, IPP Class Driver, and whether XPS-to-GDI keeps PNG | a Windows machine with printers: **Q1762 question 2** |

## 5. Other systems: should quorra become a CUPS filter?

**What they do today, with the evidence:**
- **CUPS 2.x / cups-filters 2.x** (Apache-2.0, <https://github.com/OpenPrinting/cups-filters>):
  - PDF is the job format. `pdftopdf` (libqpdf) does copies and n-up.
  - Raster is made by Ghostscript (`gstoraster`, AGPL or commercial,
    <https://ghostscript.com/licensing>) or by poppler (`pdftoraster`).
  - PostScript comes from `pdftops`, whose renderer is selectable: `gs` by default, or `pdftops`,
    `pdftocairo`, `mupdf`, or `hybrid` per printer make.
  - The README itself names transparency, especially Cairo's, as what goes wrong.
- **CUPS 3.x**: all-IPP, driverless only, no external filters (cups-filters README). Drivers become
  PAPPL printer applications (Apache-2.0, <https://github.com/michaelrsweet/pappl>).
- **IPP Everywhere**: PWG Raster required, PDF recommended. The client renders.
- **macOS**: `cgpdftoraster` in the CUPS chain, CoreGraphics by its name. It is not replaceable
  (evidence is thin, a CUPS list post of 2012).
- **Android / Mopria**: the app hands the framework a PDF (`PrintDocumentAdapter`). AOSP's built-in
  print service carries MuPDF and PWG and PCLm writers, by its file names. Mopria printers take
  PCLm, PWG Raster or PDF.

**Verdict.**
- **No CUPS driver now.** The owner's premise holds. On every system but Windows a PDF goes into the
  print system and something else renders it. The direction is client-side rendering to PWG Raster
  or PDF (CUPS 3, IPP Everywhere, Windows' own protected print mode).
- There is no filter slot left to take in CUPS 3, and the filter slot in CUPS 2 is being retired.
- **The cheap, real thing is a by-product.** Phase 1 writes PWG Raster from the oracle anyway, so a
  `quorra-pdftoraster` CUPS 2 filter (PDF in, CUPS/PWG raster out, a standalone executable) is a
  small wrapper. A PAPPL printer application that accepts PDF and drives an IPP Everywhere printer
  with our raster is a medium one.
- Either would replace Ghostscript and poppler only on the machines whose owners install it.
  OpenPrinting's renderer list grew by `mupdf` through GSoC proposals (2013, 2016, 2017), so
  adoption is possible and slow.
- The licence fits: Apache-2.0 on both sides.
- **The viewers on Linux already do the better thing**: `viewer_host::print_submission` sends the
  oracle's spool over IPP. Q1762 question 3 asks whether the owner wants the filter.

## 6. Phases

| phase | what | where it runs |
|---|---|---|
| **1** | `print-job`: sheets, bands, losses with page and object numbers, ADR 4338 point 3's repair, **ADR 4340 checks 1 and 2**, the PWG Raster and PNG-band encoders, `--dry-run` on Linux through a small `print-job` example | this VM |
| 2 | `print-windows` silent mode: queue discovery, `DEVMODE`, the XPS and GDI-PNG routes, `--max-spool`, statuses, check 3 on "Microsoft Print to PDF" in CI. The measurement of XPS-to-GDI on a v3 queue | CI and a Windows machine (Q1762) |
| 3 | `--choose` (`PrintDlgEx`), `--wait`, the C ABI and the .NET host's print through it | CI |
| 4 | a confined `print-job` worker: job object, AppContainer, win32k off. `doc/todo/35`'s Windows half | Windows |
| 5 | vector XPS, page by page, admitted by check 3 | Windows |
| 6 | if the owner wants it: a CUPS 2 filter and a PAPPL application over phase 1's PWG writer | this VM |

**Phase 1's first round, brief-sized.**
- **Slot**: build check 1 and its fixtures before anything that prints, so that the owner's
  defect class has a test before it has a route.
  - Write ADR 4340 check 2's fixtures, by hand, under `crates/viewer-core/tests/` (they need
    `Viewer` and `Query::PrintPage`). Each comment names its clause.
  - Write check 1 as a function over a print display list.
  - Measure whether the list carries annotation provenance and glyph Unicode. Build what is missing
    as a field on the existing list item, not a second list.
  - Make the fixtures pass, including ADR 4338 point 3's repair in `pdf-model`'s
    `appearance::regenerates`.
  - Add page and object numbers to the loss sentences.
- **Ledger**: §12.5.3, §12.5.5, §12.7.4.3 and §12.7.3's `NeedAppearances` row, each re-read with
  the print intent.
- **Gates**: the fast gates of `pdf-model` and `viewer-core`, and the conformance suite.
- **Out of the slot**: every Windows call.
- **Budget**: one round.

## 7. Difficulty

- **Easy**: the interpretation, the placement, the spool and the IPP submission already exist. PNG
  is a dependency the workspace has. PWG Raster is a header and run-length rows. Check 1 reads what
  selection reads.
- **Medium**: the XPS package (OPC parts, a print ticket), `DEVMODE` and the driver's quirks, and
  the spool prediction (it is arithmetic for uncompressed routes and a band-by-band running sum for
  compressed ones).
- **Hard, and unknown until measured**: what a v3 GDI driver does with an XPS package of PNG pages,
  and what fraction of real queues are v3. This is the one fact that decides whether the default
  needs the uncompressed fallback at all.
- **Hard, and the project's standing debt**: Windows confinement. There are no safe wrappers to
  reuse. The `winprint` crate exists (BSD-3-Clause, 0.2.x) and uses `unsafe` internally, which is
  evidence of the API surface and not a dependency to take.

## 8. Specification contact

- §12.5.3 Table 167: ADR 4337.
- §12.5.5: ADR 4337 point 3.
- §12.7.4.3 and Table 224's `NeedAppearances`: ADR 4338.
- Table 231: ADR 4338 point 4.
- §12.2 Table 147's print entries: ADR 4339 point 2.
- §8.11.4.5: ADR 4339 point 1.
- §12.5.6.22: ADR 4339 point 1.
- §7.6.4.2 Table 22 bits 3 and 12: section 4.2.
- §10.6.1: halftones stay inapplicable, because the job carries contone colour to a device that
  screens it (RFC 0004 §4).
- Table 29's `NeedsRendering`: ADR 4338 point 6.

The four rows ADR 4340 re-reads are phase 1's ledger work. This round changed no row.

## 9. Open questions for the owner (`doc/questions/Q1762`)

1. **The route default and the budget.** The proposal is section 3.8's order with a 512 MB
   `--max-spool`. Is the order right, and the number?
2. **A Windows machine.** Phase 2's one unknown, XPS-to-GDI on a v3 driver, needs real queues: a
   v3 PCL or PostScript driver, a v4 driver, and the IPP Class Driver. Is there a machine, and
   which printers?
3. **CUPS work, yes or no** (section 5). The recommendation is no for now, and a filter only after
   phase 1, if wanted.
4. **The executable's licence and distribution.** Apache-2.0, as the project's (2026-09-03)? Is it
   shipped as its own download, beside `quorra.exe`?
5. **A stale appearance that shows other text than `/V`** (ADR 4338 point 5). Print the appearance
   and name it, as the clause reads, or print the value?
6. **A sample.** Is there one of the documents whose jobs aborted? No public sample of the GDI
   gigabyte spools was found (section 2.2).
