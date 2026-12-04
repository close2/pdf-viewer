# 4485 — One resident account per confined interpretation

Session 2528. Status: **accepted**. Context: the owner's `doc/questions/A1745` (option 1), review
2498's construction C4 and entry R13, ADRs 1507, 1810, 1880, 2532, 2546 and 4393, `CLAUDE.md`
principle 3.

**The decision.** `pdf_model::content::resident` keeps one account per interpretation of a page.
Its total, `RESIDENT_BYTES`, is `pdf_sandbox::INTERPRETER_ADDRESS_SPACE_LIMIT` (4 GiB, now public)
less `RESIDENT_HEADROOM`. Its lines are the display list and readback, the distinct rasters (ADR
4486), the fonts' resident bytes (ADR 4487), the colour tables (presses and meshes) and the saved
graphics states (ADR 4488). `list_past` asks it beside `MAX_LIST_BYTES`, which stays the cap of the
list's line. A page whose lines together pass the total stops as a spent list does and is refused as
`Unsupported::ResidentBytes { lines, total }`, with a cut of `model/resident-bytes` on the
document's channel (A1746) and a "not fully read" mapping in `pdf-archive`.
`Interpretation::resident` carries the lines, the state stacks at their peak.

**Why the headroom is one gibibyte.** A raster is charged once its decode has made it, because
only then is there an `Arc` whose identity says whether the page already holds it. The account
must therefore leave room for the largest raster one decode makes before it is charged:
`MAX_SAMPLES` (2^28) samples at four bytes, one gibibyte.

**Pieces of a divided read** (ADR 1880) each spend a share of the total, as each spends a share of
the list's line. The shares are joined into the page's account, each raster and font still once.

**Costs.** One sum of five figures per list check. Each line is an estimate from the lengths that
make it, never the allocator's count, so the refusal is a function of the document. The list
keeps its own 2 GiB cap rather than becoming only a line. The cap's figures and tests were derived
from it (ADRs 1507 and 1810), and taking it away is a separate decision.
