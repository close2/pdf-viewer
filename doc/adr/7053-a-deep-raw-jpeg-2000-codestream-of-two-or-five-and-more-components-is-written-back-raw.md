# 7053 — A deep raw JPEG 2000 codestream of two, or five and more, components is written back raw

Session 2856. Status: **accepted**. Context: the owner's `doc/questions/A2308` (option 1), ADR 6165
stage 4, ADR 6661 §3, ADRs 2470, 2480, 2481. ISO 32000-2 §7.4.9, §12.5.6.23; ISO/IEC 15444-1 I.5.3,
Table A-11. Code: `pdf_jpx_write::signed_codestream`, `pdf-transform`'s `redact::deep::Container`,
`Walk::jpx_container` and `raw_codestream_images`. Tests:
`a_deep_two_component_raw_codestream_is_written_back_raw`,
`a_deep_five_component_raw_codestream_the_decoder_cannot_read_is_refused` (`pdf-transform`),
`a_raw_codestream_of_five_components_states_its_signs_and_reads_back` (`pdf-jpx-write`).

## 1. What the owner decided

A redaction of an image whose `JPXDecode` data is a raw codestream — no JP2 or JPX boxes — of two,
or five and more, colour components, deeper than sixteen bits or with a signed component, writes the
cleared samples back as a raw codestream, as the source was. No colour specification §7.4.9 admits
in a PDF's JPX data describes that many channels, so a file would need a box nothing conforming can
fill; the source already departed from "a full JPX file structure" by being a raw codestream, and the
output departs in exactly that way and in no new way. The dictionary's `/ColorSpace`, which §7.4.9
has govern, is carried; with no box, a raw codestream of that many components reaches this point
only under one.

## 2. The construction

- `pdf-jpx-write` gains `signed_codestream`, the raw codestream with `Ssiz` sign bits, beside
  `codestream` (now its unsigned case). The codestream is the one `file` already wraps, so the
  lossless proof (round trip, every depth) is the same proof.
- `OwnRaster`'s colour box becomes `deep::Container`: a file under the stated box (or JP2's and
  T.801's enumeration for one, three, four channels), or `Codestream`. `jpx_container` picks
  `Codestream` only for a source `is_bare_codestream` recognises with no box and a count other than
  one, three or four; a JP2 or JPX file that states no colour box, which I.5.3 makes required, is
  still refused by name.
- The opacity channel, where `/SMaskInData` carries one, goes back as the last component, where the
  source had it: a raw codestream has no `cdef`, and `/SMaskInData` alone says to read it.
- The writer is lossless whatever the source's wavelet was, so an irreversible source's decoded
  integers go back exactly; that decode is bounded where it already was (past 24 bits, refused).
- The report's departures name each such image, its component count and A2308, on its page.

## 3. What the row is left with

**Five and more components reach the writer only once the decoder reads them.** `hayro-jpeg2000`'s
raw-codestream parser (`j2c::parse`, pinned `5184ea7b`) states a colour box of its own — greyscale
under three components, sRGB from three — and its channel check then refuses five channels as "too
many"; two components pass as grey with an opacity channel, which `pdf-model` folds back into the
`/DeviceN`'s two. So a raw codestream of five and more components is refused at its planning decode
today, as it was before this ADR, and the viewer draws no such image either. The writer's half is
proven alone: `signed_codestream`'s five planes, read inside a JP2 header that states no colour box
(where the parser leaves the count to the codestream), come back exactly. The decoder's half is a
change to `pdf-sandbox`'s `jpx_under` (give a bare codestream of other than one, three or four
components that header before `Image::new`) or to the owner's fork; `pdf-sandbox` was another
lane's crate in this round, so it is left, named here and in Q2357.

§12.5.6.23 **stays `departed`**. Q2308 and ADR 6165's stage 4 said the row would leave `departed`
once this was built; the row's note names two refusals, and this ends the two-component part of
one part of the first. Still refused by name: a raw codestream of five and more components (above),
an irreversible `JPXDecode` component deeper than twenty-four bits, a 38-bit component's integer 0
outside the region (A2246), and a two-input calculator function under a
function-based shading the region meets (ADR 2528). `doc/questions/Q2357` asks whether A2308 meant
the row to leave `departed` on those remaining refusals.

## Consequences

- A shallow raw codestream of two components with a signed component now goes back
  as a raw codestream keeping its signs, where before it went under `FlateDecode` without them (ADR
  2481's fallback was for a colour box that could not be written).
