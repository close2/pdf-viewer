# 4095 — A printer that takes no PDF is refused by name, and RGB is still a PDF spool

Session 2415. Status: **accepted and built** in `crates/viewer-host/src/print_submission.rs`.
Supersedes ADR 3911's sentence "Every other printer gets the screen's RGB". Context: RFC 0009
sections 2.7 and 2.8, RFC 8011 sections 4.2.1 and 5.4.22, review 2391 finding Y17, principle 1.

## Context

ADR 3911 let the printer's answer to Get-Printer-Attributes choose the spool's colourants:
`Accepts::press_cmyk` is true where the printer takes `application/pdf` and does not say it prints
without colour, and "every other printer gets the screen's RGB". The sentence covered two cases
that are not alike. A printer that takes PDF but prints no colour is rightly sent the spool in the
screen's RGB. A printer that takes no PDF at all — one whose `document-format-supported` names only
`image/urf` or `image/pwg-raster` — cannot be sent the spool in any colourants, because the spool is
RFC 0009 section 2.8's container, which is a PDF whatever its colour spaces. `Printer::submit` sent
it as `application/pdf` regardless, so such a printer was handed a document it had said it does not
take, and nothing in the program said so.

## Decision

- `Printer::submit` takes the printer's `Accepts`, as `Printer::accepts` answered it, beside the
  grant. Where `Accepts::pdf` is false it sends nothing and returns
  `SubmissionError::NoPdf`, which carries the formats the printer named and says that
  `application/pdf` is the only one this program sends.
- The colourant choice is unchanged: a printer that takes PDF in colour is sent the press's CMYK,
  and one that takes PDF and says it prints no colour is sent the screen's RGB, as a PDF.
- `Accepts::press_cmyk`'s documentation says the two cases apart.

The submission takes the answer rather than asking again, so one print is two exchanges, not
three; a host that skips `accepts` has no `Accepts` to pass, and `Accepts::default()` names no
format, so it is refused, not sent.

## Cost

A printer that takes only a raster format is not printed to by this route at all. Rendering the
page into PWG Raster or Apple's URF would need a raster writer this program does not have; until
one is built, such a printer is printed to through the toolkit windows' own print paths, which
`doc/todo/76` row 9 keeps as their default.
