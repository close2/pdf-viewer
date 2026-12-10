# 5859 — Seven of veraPDF's readings, and two places the standard is silent

Session 2706. Status: **accepted**.
Context: ADR 5821's table of the rules veraPDF 1.30.3 fails on outputs this tree passes;
`doc/pdfa-blocking-issues.md` section 1, where each is a row.

## veraPDF's readings (the standard read for this tree)

1. **6.2.5-6 at parts 2 and 4** (`6-2-5-t03-fail-b`, `-t03-pass-b`, `-t05-fail-a`, `-b`, `-c`): a
   type 5 halftone's `Red`, `Green` and `Blue` members without `/TransferFunction`. ISO 32000-2
   §10.6.5.6 lists those three as primary components of `DeviceRGB`, and Table 130's entry is
   required only of a nonprimary or nonstandard primary component; section 6.2.5 permits it only
   where required. At part 4 the provision is withdrawn by erratum #314 (`crate::errata`). The row's
   comment already argued it (`halftone_transfer_function_only_where_required`).
2. **6.9-1 at part 2** (`6-10-t01-pass-b`, `7.10-t01-fail-a`): `/Name ()`. Section 6.9 requires
   the key and uniqueness among the configurations; an empty text string is a text string
   (ISO 32000-1 7.9.2.2) and unique when alone. veraPDF adds a non-empty condition no clause states.
   Both sources state `/Name ()` themselves.
3. **6.9-1 at part 4** (`preEnc_20141025_105451`, `isartor-6-1-11-t02-fail-a`): an embedded file
   stream with no `/Subtype`. Section 6.9 of part 4 states no MIME rule (that is ISO 19005-3's),
   and ISO 32000-2 Table 44 requires `/Subtype` only of a stream used as an associated file; neither
   output names the file from an `/AF` array.
4. **6.2.4.3-3 at part 4** (`6-2-3-3-t03-fail-b`): a Type 3 glyph's `k` with the page's
   `/DefaultCMYK` and a font with no `/Resources`. ISO 32000-2 §7.8.3's last bullet has a Type 3
   font that omits the entry inherit the page's resources, so the default space is the page's and
   is set when the glyph is drawn. (§7.8.3's second bullet asks a writer of a 2.0 file to give the
   font its own `/Resources`; that is a base-standard writer rule, noted for lane 4.)
5. **6.2.4.3-2 at part 4** (`6-2-4-3-t02-fail-a`, 4e): a 3D stream's `/ColorSpace /DeviceRGB`.
   Annex B.2.3 is part 4's own treatment of that key: any colour space is admitted, colour
   management of 3D artwork is optional, and section 6.2.4.3's conditions are stated of a colour
   space used in the graphics state, which a 3D stream is not drawn under.
6. **6.7.2.1-5 at part 4** (`6-7-2-1-t01-fail-e`): a UTF-16BE packet. ISO 16684-1 7.1 admits UTF-8,
   UTF-16 and UTF-32 and leaves the choice to the embedding standard; neither part of ISO 19005 nor
   ISO 32000-2 §14.3.2 names one (`metadata.rs`'s module comment).
7. **6.2.11.5-1 at part 2, for a Type 3 font**: the clause is wrong, the verdict right (ADR 5856).

## Where the standard is silent

- **6.6.2.3.2-1** (`7.1-t05-fail-c`, `7.18.8-t01-fail-a`, five outputs): a `dc:creator` field inside a
  `pdfaSchema` description. Section 6.6.2.3.2 requires every field of the tables to be present and
  says nothing of a field the tables do not describe; ISO 16684-1 6.3.3 leaves a structure type's
  fields to whoever defines it. veraPDF closes Table 3; this tree does not, and records the choice.
- **6.2.4.2-3 at part 4** (`6-2-4-4-t02-pass-a`): an NChannel space's `/Process` `/ColorSpace`
  carrying the output intent's profile. Section 6.2.4.2 forbids such a space where it is used, and
  section 6.2.4.4 extends that to a Separation's or DeviceN's alternate space by name and nowhere to
  the process space; whether a process space is used is the output device's (ISO 32000-2
  §8.6.6.5). The row keeps to the uses it names.
