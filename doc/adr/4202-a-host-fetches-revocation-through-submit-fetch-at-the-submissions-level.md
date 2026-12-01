# 4202 — A host fetches revocation through `submit::fetch`, at the `Submissions` level

Session 2441. Status: **accepted**; the window act in each toolkit host (ADR 4197's step 5) is not
built. Context: ADR 4197 (step 4), ADR 1327 and `doc/questions/A130` (the host checked before TLS),
ADRs 1728 and 2882 (the same level for the same act class).

## Decision

`viewer_host::revocation_fetch` holds the policy: `revocation_locations` asks the core,
`may_fetch_revocation(locations, level)` answers `Refuse` at `refuse`, a question naming every URL
at `ask` (the default), a warning at `warn` and `Send` at `send`, and refuses before the level is
read where nothing is named. The fetch is `Submitter::fetch_revocation`, one `fetch-revocation`
thread per URL collected on the window's timer, through `submit::fetch` — the scheme checked, the
URL's host checked by `check_url` before anything reaches the TLS stack, the time and size bounds,
no redirect followed. `Returned::follow_up` hands a 2xx body on as
`Command::RevocationMaterial` under the URL that was fetched; every outcome is said by
`revocation_fetched`. Nothing a document says starts it.

## Consequences

Step 5 — a key in each toolkit window that asks the level, puts the question and starts the fetches
— waits for the windows' preferences work to clear; `viewer-ffi`'s callers can already drive it.
