# 4478 — A rebuilt font is an unhinted CFF OpenType font whose coordinates cross exactly

Session 2527. Status: **accepted**. Builds ADR 4422 point 1; ECMA-388 sections 9.1.7, 9.1.7.3,
9.1.7.4, Table 9–7; the OpenType specification's required tables; Adobe Technical Notes 5176 and 5177.

## Context

ECMA-388 section 9.1.7 requires consumers to take "the OpenType font format (ISO/IEC
14496-22:2007), including TrueType and CFF fonts", and section 9.1.7.1 lets a producer subset, but
a subset "MUST be a valid Open Font Format file". The list's outlines are cubic, in ems, as `f32`.
Check 3's read-back holds the package to one level a channel (ADR 4448), so the font must give back
the outline it was given.

## Decision

1. **One font per PDF font of the job**, subset to the glyphs the job's pages fill; glyph 0 is an
   empty `.notdef`. Its nine tables are those the OpenType specification requires of CFF outlines:
   `CFF `, `cmap`, `head`, `hhea`, `hmtx`, `maxp` (version 0.5), `name`, `OS/2` (version 4) and
   `post` (version 3.0).
2. **The charstrings** are `rmoveto`, `rlineto`, `rrcurveto` and `endchar`: no hints, no
   subroutines, no width. The units per em is the largest power of two up to 16 384 that keeps
   every coordinate within ±16 383 units, and each coordinate is a 16.16 number. A coordinate is
   then the outline's `f32` times a power of two, exact for every value not below 2⁻³⁰ of an em, and
   the reader divides by the same power.
3. **Only closed outlines are carried.** Type 2 closes a subpath at the next `rmoveto` or
   `endchar`, so an open subpath would come back closed. An outline past ±1 023 ems does not fit a
   16.16 difference. Both stay paths (ADR 4480).
4. **`cmap` (3,1) format 4** maps a character to a glyph only where every showing of the glyph read
   back as that one character (ADR 4422 point 1). A run names its glyphs by index.
5. **`fsType` is 0x0004, Preview & Print.** The font exists to print this job, and the document
   holds the outline's rights. Table 9–7 then requires obfuscation [M2.44] and a Restricted Font
   relationship from the fixed document [M2.12]; both are written. The obfuscation is section
   9.1.7.3's: the part name's GUID is two hashes of the font, so a job writes the same bytes every
   time ("a 128-bit random number MAY be used"). The first 32 bytes are XORed with its bytes,
   B37 first. The part has extension `.odttf` and the type
   `application/vnd.ms-package.obfuscated-opentype`.
6. The reader reads only this layout and refuses anything else, under `Limits::elements` points.

## Consequences

The font's `hmtx` advances are rounded font units and serve only as defaults. A run states every
advance it places (ADR 4479). `print-job` takes no font dependency: the writer and its reader are
one module of about 700 lines besides its tests, and each table's layout cites its chapter.
