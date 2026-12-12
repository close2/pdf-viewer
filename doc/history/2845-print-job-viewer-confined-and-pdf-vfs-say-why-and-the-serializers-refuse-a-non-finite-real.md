# 2845 — print-job, viewer-confined and pdf-vfs say why, and the serializers refuse a non-finite real

2026-12-12, `pdf-viewer-lane6`, `round-2845` (`main` after 2840), the audit lane: review 2038's
refusal typing for three more crates, and round 2840's left item (5).

- **print-job** (ADR 6965), 33 sites: a ZIP part name not UTF-8 holds its `Utf8Error`
  (`NameNotText`), a deflate stream that does not inflate the decoder's words (`Inflate`, a
  sentence as `Deflate`'s is); `ReadError::Table` holds `DisplayListError` (six); the page size,
  root transform and em size carried the attribute's *name* where its value belonged (three);
  `ImageAsPng::NotTheImagesGrid` told apart from `Undecoded`, whose sandbox words stay unkept (a
  tally by kind). 14 counts and widths, three float parses whose text is carried, a
  `FromUtf16Error` that holds nothing, and three brushes asked for after the classification
  admitted them (`Inconsistent`) kept, each saying why.
- **viewer-confined**, 25: `ProtocolError::NotText` holds `Utf8Error`; `Uncarried` gains
  `cause: Option<Uncodable>`, set where a print page's marks do not encode, so the worker's
  sentence names the list's refusal; a generation number past a `u16` reported `u32::MAX`, now
  the number stated. 22 kept, each refusing one way (counts, widths, `try_reserve`, `from_handle`,
  `whole`, `add_clip`, `add_soft_mask`, `LanguageTag::stated`). Corrected: `Command::Open`'s
  refusal without a descriptor is a want of room; a reservation's `NoRoom` counts bytes.
- **pdf-vfs**, 9: `WireError::NotText` holds `Utf8Error`; a resolution past a `u32` reported `0`,
  now the value stated; the worker's sentences name the selection grammar's `ParseError` and the
  information file's `Utf8Error`. Five kept (a width, two counts, `from_handle`, four hex digits).
- **No silent default** among the 67 sites. **Tests**: two ZIP refusals, the grid reason, both
  transports' `NotText` and stated values, `Uncarried`'s sentence, page zero; `serialize` (table,
  stream, object stream) and `serialize_linearized` (both forms) refuse ±∞ and NaN as `NonFinite`.
- **Stage my edits reached**: page 7, read whole: it stands (`Uncarried` still names what never
  crosses). Stamped.

Ledger: no row moved. `expected-failures-current.json` unchanged (empty). No owner audit file
edited. Q2346 and ADRs 6966 to 6972 unused.

**Gates.** `final.sh` over the three crates, their 12 reverse dependencies and `pdf-syntax` (a test
file only), with `audit-diff` and `fuzz`, one run on the final source (stamp `279a9db331e807d7`):
fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3354 of 3354), audit-diff 0 (0 failed, 0 expected),
doc 0, fuzz 0, conf 100 on this paragraph's placeholder alone (539 of 540); `-p conformance` on
this record: 0 (540 of 540).

**Left, in order.** (1) Q2326, then C07. (2) Q2312, then `quorra-print`'s list. (3) A document
opened after launch is prepared nowhere. (4) Q2302, ADR 6614. (5) The next crates' `map_err(|_|`
sites. (6) `WriteError::Inconsistent`'s sentence names a clip or mask; it covers every disagreement.
