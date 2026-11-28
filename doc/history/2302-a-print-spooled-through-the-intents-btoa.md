# 2302 — A print is spooled in CMYK through the intent's BToA; the read_corpus walk keeps its reads

**Owed.** A254 item 2 owes RFC 0009 sections 2.7 and 2.8: the `ipp` submission with the DPI clamp
kept, and the spool read as a transport envelope. RFC 0009's answer 9 held the CMYK spool "until a
spool path exists", and A800 lifted that gate. `doc/todo/76` row 9 said `pdf-colour` "evaluates no
`BToA`". That was stale: `Profile::to_device` has evaluated `B2A` since ADR 0796.

**Built (ADRs 3909 to 3911).**
- `pdf_model::output_intent::press_on_page` finds the press, and it rides on `viewer_core::PrintPage::press`.
- `pdf_colour::print_conversion` converts a drawn page through the intent's `B2A`. It is tested
  against a hand-worked `B2A1`. Each distinct colour is converted once: a 300 dpi A4 page takes
  0.32 s for three colours and 1.81 s for a million, and pixel by pixel it took 3.39 s.
- `viewer_host::spool` writes RFC 0009 section 2.8's container. `spool_granted` is the one driver
  for every window. Its bytes are tested in full, read back by `pdf_syntax`, and run end to end
  through `viewer_core`.
- `viewer_host::print_submission` takes the `ipp` 8 `client` feature on our `ureq`. `PrintGrant`
  comes only from `Event::Printing`, and `Printer::at` comes from the host's URI. A printer that
  takes PDF in colour gets the press's CMYK, and every other printer gets RGB. It is tested
  against an IPP endpoint the test stands up on the loopback address, written from RFC 8010.

**Left** (todo/76 row 9, in order): wire `quorra-gtk` and `quorra-qt` to the IPP route, keeping RGB
as their default; the winit panel; the confined spool writer; drawing in the press's space from
the first mark (the 4 → 3 → 4 loss); `ipps://`.

**read_corpus (ADR 3912).** Not taken. Cold without the read-ahead the walk took 1088 s, and warm it
took 875 s, so it is 1.24 times faster, not many times. Its time goes to mounting and reading
1166 documents' layouts, not to cold reads. Both cold runs with the read-ahead died when a rayon
thread overflowed its stack, and the runs without it passed; the cause is unproven and left open.
**Ledger.** §14.11.5 stays `implemented`; its code, tests and note name the spool path.

**Gates.** Over `-p pdf-colour -p pdf-model -p viewer-core -p viewer-host -p viewer-gtk -p viewer-qt -p
pdf-vfs -p viewer-confined -p corpus-classes -p conformance`: fmt 0; clippy `-D warnings --all-targets` 0;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests` 5349 of 5350 passed, the one failure being this
record before its Gates paragraph (`every_record_since_the_rule_states_its_gates`), none of the
manifest's (it is empty); rustdoc 0; fuzz `check --bins` 0; `cargo test -p conformance` the same
one record failure, then 0 once re-run. Launch, clocks judged: 64 banded, 1 outside, which is
`script_first_run_ms` 2.811 on opt_demo (band 1.230–1.920). Main's HEAD tree (round 2299) printed
3.0–3.7 unjudged for it and this tree 3.3–3.8, so the figure is main's.

**Habit.** Never edit a script a waiter is running (bash reads it as it runs), and evict a sample inside the walk's hold, not before it queues.
