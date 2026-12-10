# 6054 — The candidate issuers are chosen by name, and a search a bound cut says so

Session 2731. Status: **accepted** and **built**. Context: RFC 5280 section 6.1; ISO 32000-2
§12.8.4.3; CLAUDE.md principle 1; review 2499 finding G10 and ADR 6005's left-over. Code:
`crates/pdf-signature/src/trust.rs` (`issuers_by_name`, `SearchBound`, `Trust::Cut`,
`Search::spent`), `verdict.rs` (`Reservation::PathSearchCut`), `policy_rules/certification_path.rs`
(`Found::Cut`). Tests: `trust::tests::certificates_listed_first_with_other_names_do_not_push_the_issuer_out`,
`a_search_cut_at_its_candidates_names_the_cut`, `a_search_stopped_at_its_steps_names_the_cut`.

## Context

The candidates were the first `MAX_CANDIDATES` (64) of the signature's and the store's
certificates in file order, unreported, so sixty-four unrelated certificates listed before the
issuer — which a later `/DSS` may do — made a valid signature `NoPathToAnyAnchor`. A search that
ran out of `MAX_STEPS` was reported the same way. Plant on the old selection and report: the three
tests failed (`NoPathToAnyAnchor { examined: 0 }`, and `Refused` where the bound had cut).

## Decision

1. **Candidates are chosen by name before the bound.** `issuers_by_name` keeps, in file order, each
   certificate whose subject is the target's issuer, an indirect CRL's issuer (which
   `crl_signers`' inner search needs), or the issuer of one already kept, for up to
   `MAX_PATH_LENGTH` levels. A certificate no such chain names can stand on no path the search
   tries, so no path is lost; the selection is linear, through a set of names.
2. **A search a bound cut is `Trust::Cut { bound, examined, refusal }`**, `bound` being
   `SearchBound::Steps` (named first: the search had not finished even its candidates) or
   `SearchBound::Candidates { named }`. It wins over `Refused`, because the paths left unexamined
   may hold one that validates; the first refusal is kept beside it. The verdict is
   `Reservation::PathSearchCut`, and the policy search `Found::Cut` with the same precedence.
3. **`anchor_revocation` applies its bound after its cheap tests**, so certificates with another
   subject never use up the signature checks it bounds.

## Consequences

- The cut is a typed answer on the verdict, not 2498's C5 `Cut` on the document's repair channel:
  the search is not a reading of the file, and that channel's classes are mapped by `pdf-archive`
  to PDF/A rows, which a path search is not.
- A path past `MAX_PATH_LENGTH` is still not a cut; it is the shape of a path, and the bound
  is argued in its own constant.
