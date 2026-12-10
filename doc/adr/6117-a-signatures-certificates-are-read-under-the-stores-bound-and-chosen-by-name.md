# 6117 — A signature's certificates are read under the store's bound and chosen by name

Session 2739. Status: **accepted** and **built**. Context: RFC 5280 section 6.1; RFC 5755
section 5; ISO 32000-2 §12.8.3.3.1; CLAUDE.md principle 1; review 2499 finding G10 (carried as
G10b) and ADR 6054. Code: `crates/pdf-signature/src/cms.rs` (`MAX_CERTIFICATES`),
`policy_rules/certification_path.rs` (`search_target`, `listed_points`),
`policy_rules/signer_attributes/certified.rs` (`issuer`). Tests:
`cms::tests::a_sixty_fifth_certificate_is_kept_and_the_read_bound_still_holds`,
`certification_path::tests::unrelated_certificates_listed_first_do_not_push_the_issuer_out_of_the_search`,
`certified::tests::certificates_of_another_subject_listed_first_do_not_hide_the_authority`.

## Context

ADR 6054 chose the path search's candidates by name before `trust::MAX_CANDIDATES` (64). Three
file-order cuts of the same size sat in front of that choice, so it did not reach them:

- `cms.rs` kept the first `MAX_CERTIFICATES` (64) of a `SignedData`'s certificates, so the
  signature's own sixty-fifth certificate never reached any search;
- the policy search (`search_target`) took the first `MAX_CANDIDATES` of those again;
- an attribute certificate's issuer (`certified::issuer`) was looked for among the first
  `MAX_CANDIDATES`, by subject, after the cut.

The queue's reading named only the second; it alone changed nothing, because the first had already
cut at the same size. Plant on the old code: the three tests failed (`64` kept where `65` were
carried; `NoChain` where the path exists; `Undecided(NoIssuerCertificate)` where the authority
was carried sixty-fifth).

## Decision

1. **The list is read under the store's bound, not the search's.** `MAX_CERTIFICATES` is
   `signature::MAX_STORE_ENTRIES` (1024): a kept entry is a slice of bytes already in memory, and
   the work a bound exists for — the signature checks over a path — is bounded after the choice
   by name. Past 1024 the rest is still ignored, in file order; that is a bound on reading a
   stranger's list, and its cost is written here: a signature carrying more than a thousand
   certificates before its issuer is unmatched, never wrongly matched.
2. **The policy search takes every certificate read** and leaves the choice to
   `trust::validate_constrained`, which chooses by name before `MAX_CANDIDATES` (ADR 6054). The
   issuer names its listed anchors are matched against are a set, so the larger list costs a
   lookup per listed certificate rather than a scan.
3. **An attribute certificate's issuer is chosen by name, then bounded**: the certificates whose
   subject is the attribute certificate's issuer are taken, and `MAX_CANDIDATES` bounds the
   signature checks over them, as `anchor_revocation` does.

## Consequences

- No signature check runs on a certificate no chain of names asks for, so raising the read bound
  adds parsing proportional to the bytes already held, and no verification.
- `certificates_only` (an `id-ad-caIssuers` answer) shares the bound, and gains the same.
