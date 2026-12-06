# 4705 — A page under its output intent names the intent's profile in its own `PrintTicket`

Session 2559. Status: **accepted**. ADR 4621's consequence, built under ADR 4665; ECMA-388
sections 9.1.9, 9.1.11 and 15.1.7; ISO 32000-2 §14.11.5.

## Context

ECMA-388 section 15.1.7: "An ICC profile, corresponding to a color space suitable for a particular
device or device type, can be identified using a PrintTicket setting", and "[i]f a consumer
recognizes that a profile given in the syntax for a page element matches the PrintTicket
output-ready ICC profile and that the PrintTicket output-ready ICC profile is suitable for the
output device conditions, then the consumer SHOULD elect to treat the element colors as
output-ready colors and not color-manage them" [S8.21]. Section 9.1.9 leaves a ticket's format
implementation-defined; the Print Schema, which `ticket.rs` already writes, states the setting as
the page-scoped `PageDeviceColorSpaceUsage` feature and its `PageDeviceColorSpaceProfileURI`
parameter, "a relative URI to the package root to an ICC profile contained in an XPS Document"
(Microsoft's Print Schema keyword pages, read 2026-12-06). Its `MatchToDefault` option applies the
profile "[i]f the device determines that the profile ... can be used as a device color space
profile"; `OverrideDeviceDefault` uses it whenever its channels match the device's primaries.

## Decision

1. **Only the output intent's profile is named.** A `DeviceCMYK` colour sent under the intent the
   oracle drew it through (ADR 4665) is the colour of the device the document was prepared for; an
   `ICCBased` space's own profile is the document's, and naming it would claim a device the file
   never stated. `ColourMark::output_intent` carries which it is, from the interpreter across the
   confined protocol.
2. **In the page's own ticket**, `/Documents/1/Metadata/Page{n}_PT.xml` ([S2.32]'s four segments),
   related from the `FixedPage`: §14.11.5's page-level intent may differ from page to page, the
   setting is page-scoped, and a part carries at most one ticket [M2.59]. The job's ticket is
   unchanged.
3. **`MatchToDefault`**, because section 15.1.7 leaves the suitability of the profile for "the
   output device conditions" to the consumer, and `OverrideDeviceDefault` would take that
   judgement from it.
4. **A page names a profile only where it wrote a colour under it**, and at most one.

## Consequences

`xps::read_pages` returns each page's named profile (`ReadPage::device_profile`); CI's
`devicecmyk-intent` print carries the ticket to Windows. Whether Microsoft's XPS consumer honours
the setting on a given driver is the consumer's, and the colour check reads the same either way.
