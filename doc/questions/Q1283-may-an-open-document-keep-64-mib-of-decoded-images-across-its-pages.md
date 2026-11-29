# Q1283 — May an open document keep 64 MiB of decoded images and profiles across its pages?

Source: round 2358, review 2327's G1 (findings H01, H02), `doc/questions/A1203`'s first half,
ADR 3999.

## What is being asked

The interpreter now keeps, per open document, the rasters and colour profiles one page decoded,
so that the next page drawing the same image or profile does not decode it again and the device
does not upload it again. `turn_path`'s new row (`generated/shared-resources.pdf` page 2, a turn
inside a document whose pages share a 2000 x 2000 photograph, its mask, a picture, an `ICCBased`
space and a press output intent) falls from about 150-270 ms to about 11-17 ms with it.

The memo needs a byte budget. The owner's word on memory kept for speed is ADR 0256's: "1 GB is
definitely too much, below 10 MB is definitely ok". One photograph of the size review 2327 names is
16 MB decoded with its mask, so a memo under 10 MB keeps none of what it exists for.

## Options

1. **64 MiB per open document** (recommended, and what the tree does now). The figure is the
   in-page raster memo's existing bound (`RASTER_BUDGET`, ADR 0374): one page's working set of
   decoded rasters. A turn needs exactly the previous page's working set, so this is the smallest
   memo that answers every turn whose shared images fit one page's bound. While a page is on
   screen its entries cost nothing, because the memo and the page's display list hold the same
   allocation. The budget bounds only what stays alive after the pages that drew it have gone.
2. **10 MiB**, inside the band that is "definitely ok". It keeps profiles and small images, but no
   photograph. The new row's turn stays at about 150 ms.
3. **A host setting**, defaulting to option 1: a low-memory host could turn the memo down or off.

## What the tree does meanwhile

It keeps 64 MiB (`pdf_model::content::MEMO_BUDGET`) and evicts the least recently used entries.
Another answer only changes that constant, or adds a setting.
