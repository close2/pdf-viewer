# 3911 — A spool goes to the printer over IPP, and the printer decides its colourants

Session 2302. Status: **accepted** and built in `crates/viewer-host/src/print_submission.rs`;
its sentence "Every other printer gets the screen's RGB" is **superseded by ADR 4095**.
Context: RFC 0009 sections 2.7 and 2.11, `doc/questions/A254` question 1, principle 3's
restriction levels, ADRs 1180, 1327, 3910.

## Decision

`ipp` 8 is taken with only its `client` feature, which is its blocking client on the `ureq` 3
already in `viewer-host`. That brings no async runtime, no `reqwest` and no second TLS stack. It
adds two procedural macros (`doc/stack.md`).

- **Only the reader's level starts a job.** `PrintGrant::of` makes a grant from `Event::Printing`
  alone, which is the core's answer at the reader's level for §7.6.4.2's bit 3. `accepts` and
  `submit` each take a grant. The grant carries bit 12's fidelity, and `PrintGrant::scale` keeps
  the DPI clamp (`printing::scale_at`).
- **The host names the printer**: `Printer::at` takes an `ipp://` or `http://` URI, such as CUPS's
  `ipp://localhost:631/printers/<name>`. Nothing a document states is read.
- **The printer decides the colourants.** Get-Printer-Attributes asks for
  `document-format-supported` and `color-supported`. `Accepts::press_cmyk` is true where the printer
  takes `application/pdf` and does not say it prints without colour. A PDF consumer reads
  `ICCBased` by §8.6.5.5, and IPP has no attribute that says more about a consumer's colour
  management, so none is invented. Every other printer gets the screen's RGB.
- Print-Job sends the spool as `application/pdf` under the job's title and returns `job-id`.
  An error status is `SubmissionError::Refused`, with the status as the printer gave it.

## Cost

`ipps://` is refused by name. A TLS submission would come under principle 3's `ring` exception, and
that exception holds only for a transmission checked the way `viewer_host::submit::check_url`
checks one. This program submits to this machine's print system or its local network.

The tests stand up an IPP endpoint on the loopback address, written from RFC 8010's encoding and
not from the client crate. They check that the operation codes, `document-format`, `job-name` and
`printer-uri` are on the wire, that the document after `end-of-attributes-tag` is the spool byte for
byte, that the printer's `job-id` comes back, and that the refusal status is kept.

The toolkit windows are not wired yet. `quorra-gtk` and `quorra-qt` print through their RGB
contexts, which stays their default wherever the printer takes no CMYK. The winit window has no
panel. `doc/todo/76` row 9 lists them in order.
