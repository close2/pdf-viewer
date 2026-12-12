# 7005 — the small crates' refusals carry their cause

Session 2850. Status: **accepted**. Context: review 2038's fix queue, the audit lane's typing of
refusals after ADRs 6885, 6901 and 6965; CLAUDE.md principle 1 (every error typed and propagated).
Code: `pdf_script::wire::WireError::Utf8`, `pdf_script_worker::wire::WireError::Utf8`,
`xfa_form::xml::XmlError::NotUtf8`, `print-windows`'s `tray_from` and `PTGetPrintCapabilities`
reading, and `print_job::xps::WriteError::Inconsistent`'s sentence. Tests:
`a_refusal_that_is_not_utf8_says_where_it_stops`, `a_packet_that_is_not_utf8_says_where_it_stops`
and `a_tray_of_two_offered_bins_says_how_many`.

## Context

Eleven crates no earlier round had taken held 50 `map_err(|_| ..)` sites: `print-windows` 9,
`pdf-script-worker` 8, `viewer-ffi` 6, `confined-transport` 6, `viewer-host` 6 (one in a test),
`pdf-script` 4, `windows-sandbox` 3, `windows-projection` 2, `xfa-form` 2, `render-cpu` 2 and
`raster-scene` 2. Most are a width or a count.

## Decision

The kinds are ADR 6885's:

1. **Carried (6).** A string on either script wire that is not UTF-8 holds its `Utf8Error`
   (three sites); so does an XFA packet that is not UTF-8, and the print capabilities document a
   provider returns (in the sentence, since `Error::Call` holds text). A tray whose offered list
   holds other than one bin says how many it held.
2. **Kept, the reason at the site (44).** Widths and counts whose sentence names the bound;
   slice-to-array conversions after a split or a `take` of that length, which cannot refuse;
   `FromUtf16Error` and `AddrParseError`, which hold nothing; float, URI and index parses whose
   text, or whose grammar, the refusal already carries; `windows-projection`'s two calls, whose
   `HRESULT` is the whole of the discarded error and is carried; `viewer-ffi`'s six, whose
   `Status` is a C enumeration with a fixed sentence (its own documentation says where a caller
   reads the rasteriser's words); `render-cpu`'s glimpse, whose caller draws the list whole and
   reports that draw's refusal.
3. **`WriteError::Inconsistent` is one variant, its sentence corrected.** Every construction is the
   writer meeting what the classification that admitted the page rules out — a clip or mask the
   list does not hold, a tiled region the table does not hold or holds as another part, a brush the
   table admitted and the writer cannot state. One cause, so one variant; the sentence no longer
   names only the first.

No site turned a refusal into a silent default. Two report a value other than the one stated,
both unreachable and both in a type outside this lane: `viewer-host`'s `Frame::planes` states
`u32::MAX` for a dimension past `u32` (`pdf_render::video::ConversionRefused` holds `u32`s), and
`raster-scene` names a clip count past `u32` as `UnknownClip`; each site's comment says so.

## Consequences

The three `Utf8`/`NotUtf8` variants gain a payload; no crate outside their own matches them by
name, and the fuzz targets name the type only. Sentences change only where a refusal now names its
cause, and `Inconsistent`'s.
