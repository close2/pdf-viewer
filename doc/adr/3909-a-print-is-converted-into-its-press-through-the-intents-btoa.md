# 3909 — A print is converted into its press through the output intent's BToA

Session 2302. Status: **accepted** and built in `crates/pdf-colour/src/print_conversion.rs` and
`pdf_model::output_intent::press_on_page`.
Context: ISO 32000-2 §14.11.5 (Table 401), RFC 0009 sections 2.6 to 2.8, `doc/questions/A254`
item 2, `doc/todo/76` row 9, ADRs 0009, 0272, 0796, 2757.

## What was owed, and what was already there

Table 401: "The output transformation uses the profile's "from CIE" information (BToA in ICC
terminology)". RFC 0009 section 2.6 held the CMYK spool back "until a spool path exists at all",
and A800 lifted the trigger gates. Row 9 said `pdf-colour` "evaluates no `BToA`"; that was stale.
`Profile::to_device` has evaluated `B2A0`, `B2A1` and `B2A2` (`mft1`, `mft2`, `mBA `) since ADR 0796,
chosen by intent since ADR 2757, for converting into a press blending space. What was missing was
a print's use of it.

## Decision

`PrintConversion` holds an output intent's four-component profile and one `Rendering`. It converts a
drawn page, straight-alpha RGBA, into eight-bit CMYK. The pixel is laid on white paper. sRGB, the
CIE-based definition this processor gives its device spaces (§10.3.2), goes to D50 XYZ by the route
a `DeviceRGB` mark takes into a press. Then it goes through `Profile::to_device` under the job's
intent. A profile of other than four components, or one with no `B2A`, is refused by name
(`NotAPress`). §14.11.5 names that table, and nothing stands in for it.

**One intent a job.** A composite raster does not know which object stated which intent. The
caller passes the intent, and `Rendering::compensating()` (Table 51's initial intent, and §11.4.7's
for the page group) is the default.

`press_on_page` finds the profile by `selected`, so a print converts into the press the page was
drawn through. It returns the parsed profile, its decoded bytes for the spool to state, and the
intent's presentable name. `viewer_core::PrintPage::press` carries it. Whether to apply it is the
host's and the printer's decision.

## Cost

- **The 4 → 3 → 4 loss §8.6.5.7 names.** A `DeviceCMYK` colour in the press's own space reaches the
  spool as RGB, so a pure-`K` black comes back as whatever the table answers for that RGB. To avoid
  that, the page would be drawn in the press's space from the first mark. That is the next step,
  and it is not built.
- **Time.** Measured by `separation_cost` (`cargo test --release -p pdf-colour --lib -- --ignored`).
  The page is 300 dpi A4 (8.7 Mpx) through GRACoL 2006. With the map of distinct colours, three
  flat colours take 0.316 s and a million distinct colours take 1.806 s. Without the map, the
  three-colour page takes 3.386 s, pixel by pixel. So each distinct colour is converted once, and
  the map is the memory cost: one entry for each distinct colour.

The test checks against a hand-worked `B2A1`: sRGB white is (0.517 908, 0.500 008, 0.587 435, 0) through
an affine table, worked in the test's comment from the sRGB matrix and ICC's sixteen-bit XYZ encoding.
