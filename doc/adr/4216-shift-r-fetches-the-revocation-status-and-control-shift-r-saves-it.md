# 4216 — Shift + R fetches the revocation status, and Ctrl + Shift + R saves it into the document

Session 2445. Status: **accepted**. Context: ADR 4197 (step 5), ADR 4202 (`may_fetch_revocation`
and `Submitter::fetch_revocation`), ADR 2886 (Shift + T's trusted lists), ADR 1985 (Ctrl + Shift +
A), ADR 4215 (the save).

## Decision

- **Keys.** `WindowAct::FetchRevocation` on Shift + R and `WindowAct::SaveRevocation` on Ctrl +
  Shift + R, in `viewer_host::keys`' one table. `r` alone stays the restrictions menu; Shift is the
  modifier this table reads for a second job on a letter (`Print`'s reason), and the save is that
  key with Control added, as choosing the archive again is Shift + A's. Shift + R stays while a
  presentation runs, since its question is held as Shift + T's is (ADR 2309); Ctrl + R has no row.
  The standard names no key for either. Both are in `menu::ENTRIES` ("Fetch the revocation status",
  "Save the fetched revocation material"), so the GTK and Qt menus show them.
- **One carrying-out.** `NativeWindow::fetch_revocation` asks the core for
  `Query::RevocationLocations`, asks `may_fetch_revocation` at the window's `Submissions` level and
  refuses and says, asks (`Asked::Revocation`, `Subject::Revocation`, every URL named), or starts
  one `fetch-revocation` thread per location; `take_the_answers` already says each outcome and
  hands a 2xx on as `Command::RevocationMaterial`. A `warn` sentence goes with the first answer.
  `NativeWindow::save_revocation` sends `Command::SaveRevocation`, whose file comes back as every
  save's. GTK, Qt and `viewer-ffi`'s window (the Windows host) dispatch to these; the C ABI's acts
  gain `QUORRA_ACT_FETCH_REVOCATION` (26) and `QUORRA_ACT_SAVE_REVOCATION` (27), carried out inside
  the library so the C# window sees `QUORRA_ACT_NOTHING`. `viewer-ui`'s `quorra` carries the same
  steps in its own dispatch.
- **Tested over the loopback.** `fixtures/fetched_revocation_loopback/` is `generate.sh`'s output
  with `CRL_URL` and `OCSP_URL` naming `127.0.0.1:47391`, a fixed port because the certificate is
  signed before the test runs; the window test binds it, and a port already taken fails that test
  by name rather than reaching the network.

## Consequences

No `dotnet` ran, and `cargo check --target x86_64-pc-windows-gnu` reaches `viewer-core` and
`viewer-confined` but not `viewer-ffi`, whose `ring` (under `viewer-host`'s TLS) wants a MinGW C
compiler this machine lacks; the C# constants are checked against the header by `viewer-ffi`'s
`header_and_interop_agree`.
