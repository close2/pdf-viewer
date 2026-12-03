# 4365 — A critical CRL entry extension this reader does not process makes the list silent

Session 2510. Status: **accepted**. Context: review 2468 finding S02; RFC 5280 section 5.3; the
list-level rule of section 5.2.5 that `from_list` already applied.

Section 5.3: "If a CRL contains a critical CRL entry extension that the application cannot
process, then the application MUST NOT use that CRL to determine the status of any certificates."
`entry_extensions` recognised `reasonCode`, `invalidityDate` and `certificateIssuer` and never read
an extension's criticality. So a list one of whose entries carried an unknown critical extension
still answered Good for every certificate it did not list.

**Decision.** `entry_extensions` reports the first critical entry extension outside those three.
A walk stopped at its bound reports one with no identifier, as `crl_extensions` does. The private
`CertificateList::search` collects it over every entry walked, whoever's certificate the entry is
about. `from_list` answers `Unknown(UnrecognisedCriticalExtension)` for a certificate the list does
not name, beside the `crlExtensions` rule. **A certificate the list does name is still revoked**,
which is the reading `from_list` already takes of section 5.2.5. An issuer's statement of
revocation is not withdrawn by an extension this reader cannot read. `entry_named` keeps its
signature.

**Evidence.** `revocation/silence_tests.rs::a_critical_entry_extension_this_reader_does_not_process_makes_the_list_silent`:
an entry for another serial with a critical extension under an unregistered identifier gives
Unknown, the same entry non-critical gives Good, and the leaf listed with it is Revoked.

**Cost.** One comparison per entry extension, inside a walk that already reads every one.
