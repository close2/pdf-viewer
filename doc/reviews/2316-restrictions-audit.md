# 2316 — A document's restrictions against their four levels

Round 2316, read-only, on main at `6485f55b4`. It audits every place a document limits what its reader
does, or triggers something on the reader's machine, against `CLAUDE.md` principle 3's section "A
document's restrictions are the reader's to set, and they have levels". The rule has four parts: the
restriction can always be turned off; it has four levels (`off`, `on`, ask, warn); it is asked once, in a
place a host can supply; and it is never decided inside `pdf-model`. The findings use 2038's schema, with a
severity, a failing test and a fix group, and are in
[`2316-restrictions-audit/findings.json`](2316-restrictions-audit/findings.json). There are 12 findings:
none high, 5 medium and 7 low. Nothing was fixed, and no `cargo` command ran.

## What holds

The design holds. `pdf_model::restriction` reads seven sources and decides nothing: Table 22, `/DocMDP`,
Table 236's `/P`, the field lock, `FieldMDP`, Table 167 bit 10, and §12.11.6's requirements, plus the
`Save`, `Print` and `OpeningCancelled` flags of XFA scripts. `Level::verdict` is the one function that
applies a level. `viewer-core` asks it through `standing`/`verdict_of` for all eleven operations: Copy (Extract),
Annotate, FillInForm, Modify, Print, PrintFaithfully, Assemble (archive), Process (open), Save,
HandOverMedia and OverridePreference (`/Enforce`, `warn` by A834). `pdf-transform` asks it once, in
`consult`. `viewer_core::RestrictionPolicy` defaults to `off`, with OverridePreference at `warn`.

All eleven operations have names in the C ABI (`QUORRA_RESTRICTED_*`, 0 to 10) and in WinUI's constants.
GTK, Qt, quorra, the C ABI window and WinUI all draw `Restrictions::rows()`: both scopes (ADR 1145) and
five acts under the machine group.

The acts a document asks of this machine each have four levels in `viewer_host::policy`, carried by one
`Settings`:

| act | default |
|---|---|
| Links | ask, ADR 1155 |
| RemoteDocuments | ask, ADR 1227 |
| EmbeddedDocuments | ask, ADR 1331 |
| Submissions | ask, which also covers fetched imports, signature policies and trusted lists |
| Scripts | off, A193 |
| LaunchedDocuments | ask, A562 and ADR 2185 |
| MediaFiles | ask, which also covers sound and video played here |

No document can raise any of these levels. A document's own requests (`/Enforce`, an XFA `cancelAction`)
are restrictions that go through the levels, not changes to them.

## Settled by an ADR or an owner answer, and not filed

These refuse at every level by a documented decision:

- **Starting a program.** §12.6.4.6's departure, ADR 1358, made under principle 3's sandbox.
- **Link schemes outside `http`, `https` and `mailto`.** ADR 1155, `LINK_SCHEMES`.
- **Import paths outside the document's directory.** ADR 1369.
- **In `quorra-confined`, embedded documents and signature-policy copies.** The window holds one document.
- **Scripts in `quorra-confined`.** Pinned `off` by A193.
- **Mail, the filesystem, the network and the application's chrome, from a script.** A193's Tier 2.

Each of these is a claim about the machine's safety rather than a restriction a document asserts. Q1157
asks whether the owner reads the first three the same way.

## The confined window

The policy crosses the protocol: `Command::Restrict` encodes both scopes for every operation in
`RestrictionPolicy::OPERATIONS`. The worker computes the restriction verdicts, and the broker shows the
worker's `Asking` notes on its own card. A hostile worker can therefore only refuse more, or obey less, of
what the document asserts, and both are the reader's own interest. It cannot reach any machine act. Every
`OpenUri`, `Submit`, `NeedsFile` and `Media` the worker sends is decided again in the broker, at the
broker's own levels (`asking.rs`, `sending.rs`). One gap is a host-control gap, not a protocol gap: the
window has no runtime control for the restriction levels (**R04**), and it refuses `--media-files=` at
launch (**R03**).

## The findings, by fix group

- **G1, restrictions decided in `pdf-model` or skipped.**
  - **R01**: Table 99's `/Locked` is refused inside `ViewState::set_group`, and silently.
  - **R02**: Table 227's `ReadOnly` is filtered in `set_field` with no level, while bit 10 on the same
    widget has all four (Q1156).
  - **R07**: a window's attachment save asks no level, while the batch tool asks Extract.
- **G2, host controls.**
  - **R03** and **R04**: in `quorra-confined`.
  - **R05**: links and remote documents have no runtime control in any window. ADR 1155 §5's reason
    expired with ADR 1331's group.
  - **R08**: §12.7.6.4's import has no level.
  - **R09**: `/PageMode /FullScreen` has no level (Q1157).
- **G3, scripts.**
  - **R06**: A193's answer (4) is unbuilt. `app.launchURL` and `this.submitForm` are refused at every
    level, `this.getURL` is not in the table, and the `print` row's reason has expired.
- **G4, words.**
  - **R10**: the menu calls Assemble inert, but the archive verb asks it.
  - **R11**: `restriction.rs` says a window's copy is the host's, but `Command::Copy` asks Extract.
- **G5, the batch tool.**
  - **R12**: `--restrictions` is one level in `quorra-transform` and `operation:level` pairs in every
    window.

The order to take them is G1, then G2, then G4, which is small and can ride with either, then G3 and G5.

## Read and not read

**Read:**

- `pdf_model::restriction` (the module, `Operation`, `asserted`, `Level`, `decide`)
- `viewer_core`'s `RestrictionPolicy`, and the `editing`, `printing`, `opening` and `media` call sites
- `viewer_host::policy`: `settings`, `launched`, `media` (its levels), links, remote documents,
  submissions, scripts and imports
- `viewer_host::restriction` (the rows) and `native_window::requests` (imports)
- `presentation`
- `quorra-confined`'s arguments, permissions and events
- `viewer-confined`'s `Restrict` encoding
- the C header's restriction and policy constants, and WinUI's `Permissions.cs` and constants
- `pdf-script`'s Tier 2 table
- `pdf-transform`'s `operation`, `consult` and the CLI's `policy`
- the `usage_rights` withdrawal in `view/writing.rs`
- ADRs 0120, 0212, 0803, 1155, 1358 and 3413 where cited, and A193

**Not read:**

- The GTK and Qt dialogue code beyond confirming that they draw `rows()` and handle every `Subject`.
- XFA's field `access` attribute.
- `pdf_signature`'s permission readers below `permissions()`.
- The raw C ABI session's event handling. Its caller supplies the policy, which is the rule's shape.
- Table 167 bit 8 `Locked`. No edit in the tree moves or deletes an annotation, so nothing reaches it
  yet. It belongs in `asserted` the day one does.
