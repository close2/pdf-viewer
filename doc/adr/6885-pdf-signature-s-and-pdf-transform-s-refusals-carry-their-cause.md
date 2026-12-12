# 6885 — pdf-signature's and pdf-transform's refusals carry their cause

Session 2835. Status: **accepted**. Context: review 2315 finding E15's remainder (ADRs 6653 and
6846, which did `pdf-archive-convert` and `pdf-pki`); CLAUDE.md principle 1 (every error typed and
propagated). Code: `certificate_signature::{Unverified, Stopped}` (re-exported as
`pdf_signature::trust::{Unverified, Stopped}`), the `Der`/`Encoding` variants of the reading errors
in `trust/names.rs`, `trust/policies.rs`, `policy_rules/signer_attributes.rs`, `pss.rs`, `dsa.rs`,
`ecdsa.rs`, `qc_statement.rs` and `attribute_certificate.rs`, and the sites in `pdf-transform`'s
`merge.rs`, `split.rs` and `confined.rs`. Tests:
`a_signature_not_verified_says_whether_the_pair_or_the_scheme_stopped_it`,
`an_encoding_that_runs_short_says_so`, and a truncated case beside each family's malformed ones.

## Context

`pdf-signature` held 110 `map_err(|_| ..)` sites and `pdf-transform` 14. Most turned the DER
reader's `DerError` into a variant that says "not this type's syntax", so a value cut short and a
value of the wrong type read the same. The arithmetic shared by certificates, CRLs and OCSP
responses answered a `String` naming the algorithm for every refusal, so a signature shorter than
its modulus was reported as an algorithm this program does not compute.

## Decision

Each site is one of the kinds ADR 6846 named, and says which:

1. **Carried.** A reading error gains a variant holding `DerError` — `Der(DerError)` where the
   type names no member, `Encoding(member, DerError)` where it does — beside its `Malformed`, which
   keeps meaning "read, and not the type's syntax". `certificate_signature::verify` answers
   `Unverified::NotComputed(algorithm)` for a pair this program does not compute and
   `Unverified::Stopped { algorithm, cause }` where the scheme refused before its arithmetic;
   `Stopped` carries `Pkcs1Error`, `DsaError`, `EcdsaError` or `EdDsaError` whole, and a PSS
   problem as its sentence, because `ParameterProblem` borrows the file's bytes.
   `PathRefusal::AlgorithmNotVerifiable` and `revocation::Undetermined::AlgorithmNotVerifiable`
   hold an `Unverified`, and `revocation.rs`'s private copy of `verify` is gone. A revocation
   list's unreadable scope carries `X509Error`, a timestamp that is not CMS carries `CmsError`
   (`TokenRefusal::NotSignedData`), an integer that does not parse its `ParseIntError`, a string
   that is not UTF-8 its `Utf8Error`, and a merge or split that runs out of numbers the
   assembly's `AssemblyError` after its sentence.
2. **Renamed, not dropped.** Two helpers name the member they were written for (`key_length`
   names `minKeyLength`; a trusted list's `text` names `Name`). Where another member is read
   through them, the site renames `Malformed` alone and passes every other refusal through.
3. **Nothing to carry.** `policies::TooLarge` is a unit struct, named as the closure's pattern.
4. **Uniform.** A password's bytes that are not UTF-8 (`pdf-transform`'s confined broker): where
   they stop is a fact about the secret. The `signature` crate's error (ECDSA scalars and point,
   an Ed25519 key) is opaque by design and says no more than the variant.
5. **A count or a width.** `try_from` of an integer and `try_into` of a slice to an array refuse
   for one reason, which the variant names: seven in `pdf-signature`, four widths there, seven in
   `pdf-transform`.

## Consequences

The variants and payloads are additions to `#[non_exhaustive]` enums except `names::Unreadable`,
`policies::Unreadable`, `signer_attributes::Unreadable`, `attribute_certificate::Unreadable` and
`pss::ParameterProblem`, whose only matchers outside their modules are this crate's and
`viewer-core`'s `{why:?}`. Sentences a reader is shown change only where a refusal now names its
cause; every sentence a test reads elsewhere is unchanged.
