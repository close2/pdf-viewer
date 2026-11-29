# 3985 — A `/V` and an `/R` are read as Tables 20 and 21 pair them, by a stated repair, or not at all

Session 2354. Status: accepted. Context: review 2334, finding P05
(`doc/reviews/2334-encryption-audit/findings.json`); ISO 32000-2 §7.6.2 Table 20, §7.6.4.2 Table
21, §7.6.4.3.2 Algorithm 2; ADR 3477 (the repair channel).

## Context

The standard security handler read `/V` and `/R` independently: `/R` chose the key derivation, `/V`
chose the data cipher and the key's default length, and nothing compared them. So `/R` 6 under `/V`
2 authenticated by Algorithm 2.A and then decrypted every object with RC4 under the 32-byte AES key,
which is noise; `/R` 2 with `/Length 128` derived a 16-byte key where Algorithm 2 step (i) says "n
shall always be 5 for security handlers of revision 2"; and `/V` 0 ("An algorithm that is
undocumented. This value shall not be used.") and `/V` 3 ("An unpublished algorithm … This value
shall not appear in a conforming PDF file.") were read as Algorithm 1 with nothing recorded.

## Decision

Table 21's `/R` row names the `/V` each revision is "if the document is encrypted with": 2 with
`/V` below 2, 3 with `/V` 2 or 3 (or 1 with a revision 3 permission cleared), 4 with `/V` 4, 6 with
`/V` 5; revision 5 "[s]hall not be used" and keeps its reading beside `/V` 5 as the ExtensionLevel 3
supplement wrote it. The revision decides the key derivation and `/V` the cipher, so
`crypt::version_and_revision` sorts every pair three ways:

| `/V` | `/R` | answer | why |
|---|---|---|---|
| 1; 2; 4; 5 | 2 or 3; 3; 4; 5 or 6 | read | Table 21's own pairs |
| 0 | 2 to 4 | read as `/V` 1, repaired | undocumented: no algorithm stated, so the revision's handler reads it as the documented 40-bit value beside it |
| 3 | 2 to 4 | read as `/V` 2, repaired | unpublished: the same, with `/Length`'s key |
| 2, 3 | 2 | read with a 5-byte key, repaired | Algorithm 2 step (i) and Algorithm 3 step (d) fix `n` at 5 whatever `/Length` says |
| 1 or 2; 4 | 4; 3 | read, repaired | the revision's Algorithm 2 gives a key the `/V`'s cipher takes |
| 4 | 5, 6 | read by its `/CF`, repaired | only `AESV3` passes §7.6.4.1's pairing loop, which agrees with the revision |
| 0 to 3 | 5, 6 | refused by name | a 256-bit key only AES-256 takes, under a `/V` that names RC4 and no crypt filters |
| 4 | 2 | refused by name | step (i)'s 40 bits against the `/V` 4 row's 128 |
| 5 | 2 to 4 | refused by name | Algorithm 2 gives at most 16 bytes; the `/V` 5 row fixes 256 bits |
| below 0, past 5 | any | refused by name | Table 20 defines no such code |

A repaired pair is recorded as `syntax/encryption-version-revision` (ADR 3477's channel), which
`pdf-archive` maps to `file-structure/no-encryption` beside section 5.1's row, as it maps the other
encryption repairs. The public-key handler has no `/R` and is untouched.

## Consequences

A file that opened to noise now refuses with the pair named; a revision 2 file with a `/Length`
that disagrees with step (i) opens; the four non-conforming readings say so. Tested by
`crates/pdf-syntax/tests/encryption_fixtures.rs` (files encrypted by the clause's steps) and
`crypt::tests::a_version_and_revision_are_read_as_tables_20_and_21_pair_them`.
