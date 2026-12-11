# 6368 — A revocation list that was not searched is reported as a revocation not searched

Session 2770. Status: **accepted**. Context: CLAUDE.md principle 1; RFC 5280 section 6.3.3 (j);
review 2315 finding E06. Code: `pdf_signature::verdict::applicability`'s `revocation_times`,
`TimeKind::RevocationNotSearched`, `Unsearched`; `viewer_core::notes`' times sentence. Test:
`verdict::applicability::tests::a_list_too_long_to_search_is_a_revocation_not_searched`.

## Context

REQ-4.5-01 d) ii) 4) asks for the revocation time of the signer's certificate. `revocation_times`
read each list from the certificate's issuer with `if let Ok(Some(entry))`, so `entry_for`'s
refusal — more than `MAX_REVOKED_ENTRIES` entries, or entries that do not read, documented as a
search that stopped early and may not report "not listed" — gave the same times as a list naming
nobody. The validation path reports the same refusal as `Undetermined::TooLarge` or `Unreadable`.

## Decision

A refusal is a timing of its own kind, `RevocationNotSearched { why }`, at the list's `thisUpdate`
and with the list's assurance, beside its `ListIssued`. `why` is `Unsearched` (`TooManyEntries`,
`EntriesUnreadable`), a `Copy` enum because `TimeKind` is one. The viewer's times sentence words it:
the list was not searched, so whether it revokes the certificate is not known.

## Consequences

`TimeKind` gains a variant, so every exhaustive match states it; the viewer's is the one outside
the crate. The fixture is a list of 100 001 twenty-octet entries, inside `der::MAX_VALUE`, so it is
the entry bound and not the reader's that stops the search.
