# 6846 — pdf-pki's refusals carry their cause, except where the cause is the secret's

Session 2830. Status: **accepted**. Context: review 2315 finding E15's remainder (ADR 6653's
consequences); CLAUDE.md principle 1 (every error typed and propagated) and principle 3. Code:
`OaepParameterError::Der` (`crates/pdf-pki/src/rsa/oaep.rs`), `EnvelopeError::Agreement` and
`EnvelopeError::Unwrap` (`crates/pdf-pki/src/enveloped.rs`), the sites in `enveloped.rs`,
`enveloped/agreement.rs`, `ec.rs` and `key_wrap.rs`. Tests:
`parameters_that_are_not_der_say_where_its_reading_stopped`,
`an_originator_point_off_the_curve_and_a_wrapped_key_of_no_block_length_say_why`.

## Context

Thirty-one `map_err(|_| ..)` sites in `pdf-pki` turned a typed error into a constant refusal. Some of
those constants are deliberate: a decryption that told its failures apart is an oracle. The rest
dropped a cause that is in the clear.

## Decision

Each site is one of four kinds, and says which at the site:

1. **Carried** (thirteen sites). RSAES-OAEP's parameters that are not DER carry `DerError`
   (`OaepParameterError::Der`, nine sites), which the envelope passes on as `EnvelopeError::Der`. An
   elliptic-curve agreement refused — the originator's point off the curve, the product the identity
   — carries `EcError` (`EnvelopeError::Agreement`, two). A key wrap refused for a length, of the
   wrapped key or of the key-encryption key, carries `KeyWrapError` (`EnvelopeError::Unwrap`, one site
   whose integrity arm stays uniform). A CBC vector that is not one block is `Malformed` by name (one;
   `ContentCipher::of` checks the length first, so this answers what it lets through). All
   of these are decided by what the envelope carries in the clear or the key declares.
2. **Uniform, because the cause is the secret's** (nine sites and one arm). RSA key transport's
   decryption, whose failures RFC 8017 sections 7.1.2 and 7.2.2 forbid an opponent to distinguish;
   CBC's padding, whose failure is Vaudenay's oracle; RFC 3394's integrity check, decided by the
   key-encryption key the secret scalar agreed; and a content key of a length its cipher does not
   take (seven sites, one per cipher), since that key is the private-key operation's output. Each
   stays `EnvelopeError::Decryption`.
3. **Nothing to carry** (eight: `ec.rs`'s four, `key_wrap.rs`'s four). `elliptic_curve::Error` and
   `cipher::InvalidLength` are unit structs: the closure names the type as its pattern, `|InvalidLength| ..`, so the variant is the
   whole of what the cause says and the compiler refuses the site if the type ever gains a field.
   The seven content-key sites and the vector's name the type the same way.
4. **A count** (one): `u64::try_from` of a length, which no target this builds for overflows, as
   ADR 6653 kept its two `u16::try_from` counts.

## Consequences

`pdf-syntax`'s §7.6.5.1 scan reads `Agreement` and `Unwrap` as its `UnsupportedEncryption` — the
envelope's fault — where they were the private key's `RecipientKey`. The two variants and `Der` are
additions to `#[non_exhaustive]` enums.
