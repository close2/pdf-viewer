# 4331 — The save-a-copy question offers revision 6 beside the carried handler

Session 2503. Status: **implemented**. Context: the owner's `doc/questions/A1635` (option 3 of
Q1635, from review 2471's finding 2471-M02), A1223, ADRs 4172, 4219 and 1161; ISO 32000-2 §7.6.4.1,
§7.6.4.3.3 Algorithm 2.A, §7.6.4.4.7 to §7.6.4.4.9 Algorithms 8 to 10, Table 20, Table 25.

## Context

ADR 4219 writes the copy a refused update offers under the source's own handler at revisions 2 to
4, so both of the source's passwords still open it, and rejected revision 6. A1223 had asked for
revision 6 via `Protect`. The owner answered Q1635 with option 3: the carried copy stays the one-press
default, revision 6 is offered beside it in the same question, and the carried copy is labelled weak,
naming its algorithm. Record 2439 named a `viewer-core` → `pdf-transform` edge as the obstacle to
reaching `Protect`'s revision 6.

## Decision

- **Revision 6 is computed in `pdf-syntax`, not in `pdf-transform`.** `Protect` calls
  `pdf_syntax::serialize::serialize_encrypted`, whose `Protected::new` runs `crypt::revision6`
  (Algorithms 8, 9 and 10) and writes the `/V 5 /R 6 AESV3` dictionary (ADR 1161). `fresh_copy` lives
  in the same crate, so it takes `pdf_syntax::write::CopyEncryption::{Carried, Revision6(Protection)}`
  and calls `Protected::new` itself. No dependency edge is added and no algorithm is written twice:
  the obstacle record 2439 named was the transform, never the algorithm.
- **Nothing of the source's handler crosses into a revision 6 copy.** The assembly does not carry the
  source's crypt filters, so a §7.4.10 `/Crypt` stage naming one is dropped and the stream takes the
  copy's `/StmF` (`carried_stream_dictionary`, ADR 4235). `Access::ALL` and `/EncryptMetadata true`
  are ADR 1161's defaults.
- **The label is decided from the handler.** `Document::handler_cipher` names the weakest method among
  `/StmF`, `/StrF`, `/EFF` and `/CF` as a `pdf_syntax::HandlerCipher` (RC4 with its key length,
  AES-128 or AES-256). `Event::FreshCopyOffered` gains `carried`, a value no host can derive.
  `viewer_host::saving::fresh_copy_question` turns it into the words and both labels, and adds
  "weak, deprecated in PDF 2.0" where Table 25 marks `V2` or `AESV2` so.
- **The command changes shape**, not number: `Command::SaveFreshCopy { protection: CopyProtection }`,
  where `CopyProtection::Revision6` carries two `Secret`s. A held save keeps them in an `Arc`
  (`HeldCopy`), because `Secret` is deliberately not `Clone`. The confined wire carries both, and its
  greeting moves to `PDFVCF21`. The C ABI gains `quorra_save_fresh_copy_revision6` and
  `quorra_window_fresh_copy_revision6`. `QUORRA_OWED_FRESH_COPY`'s text puts the two labels before the
  words, and `QUORRA_ABI_VERSION` does not move.
- **Each password is typed twice and an owner password is required** (`revision6_refusal`). A copy
  under a mistyped password keeps the edits from the person who made them. An empty owner password is
  the one every reader tries first. This is a choice, not something the standard asks.

## Hosts

GTK, Qt and the WinUI window (through the C ABI) each offer both copies in one dialogue. The carried
copy is the default button, and the revision 6 button is enabled once the check passes. The WinUI
window states the check in C#, beside the Rust one, because it gets no Rust callback while the person
types. `quorra` (winit) and `quorra-confined` offer no copy, as before ADR 4219: they have no dialogue
to put a chooser in, and they say where the copy can be made.

## Consequences

A copy at revision 6 opens with the two typed passwords and with nothing else, including the
source's passwords. The carried copy opens as ADR 4219 says.
