# Q1835 — Should the XPS writer send the document's own colours and JPEG bytes?

Source: round 2519, revising RFC 0017 after `A1762` ("no rasterization but using the XPS API
"correctly""), and ADR 4426.
Status: **open** — answered when `A1835-should-the-xps-writer-send-the-documents-own-colours-and-jpeg-bytes.md` exists beside this file.

## Why it needs the owner

ADR 4426 sends what the screen shows: every colour as the oracle's sRGB, every image as PNG of
its decoded samples. Both keep a printed page equal to the screen's and keep the document's bytes
away from Windows' parsers. Each has a price only the owner can weigh against that.

## The questions, each with a recommendation

1. **Native colour.** ECMA-388 section 15.1 lets a package state CMYK, N-channel and named (spot)
   colours through ICC profiles, so a CMYK document's black text could reach a laser printer as
   K only, and a spot ink as itself. The page would then be the printer's colour management of the
   document's values, no longer the screen's sRGB, and check 3 could compare it only within a
   colour tolerance.

   *Recommendation*: the oracle's sRGB by default, and a `--native-colour` option later, each
   colour space a construction with its own ADR.

   Options:
   - sRGB only;
   - sRGB by default, native colour as an option;
   - native colour by default.
2. **JPEG bytes.** An image stored as `DCTDecode` is sent as PNG, three to ten times larger,
   because its bytes would otherwise reach Windows' JPEG decoder outside this tree's confinement
   (principle 3). Passing them through keeps the spool at the document's size for photographs.

   *Recommendation*: PNG always, as ADR 4426; the spool stays bounded by section 2.3's *zlib bands*
   figure of the image's area at the job's resolution.

   Options:
   - PNG always;
   - the JPEG passed through, after this tree has decoded it successfully once;
   - re-encoded as JPEG by this tree (a second lossy generation).
