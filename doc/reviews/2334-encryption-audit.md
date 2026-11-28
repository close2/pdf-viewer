# 2334 — Encryption audited against clause 7.6

A read-only round on main at `6efcad871`; worked in the worktree `pdf-viewer-audit3`. Nothing was
built, run or fixed. The round compared `pdf-syntax`'s security handlers with ISO 32000-2 §7.6 and
principle 3. It read `crypt.rs`, `crypt/public_key.rs` and `document/encryption.rs`, and the three
writers that encrypt or decline to: §7.5.6's incremental update (`write.rs`), the whole-file
serializer and linearizer (`serialize.rs`, `linearize.rs`), and `pdf-transform`'s `Protect` with
the verbs that call it. The findings are in
[`2334-encryption-audit/findings.json`](2334-encryption-audit/findings.json), in review 2038's
schema: **7 findings, 1 high, 3 medium, 3 low**.

Earlier work was checked so that nothing is filed twice: reviews 2307 to 2333, and in particular
2307-S01 (decryption in the unconfined process), 2308-T04 (the AESV2 key test), 2312-A01 (where
`Secret` lives), 2316 (the restriction levels) and 2326-F10 (`merge_trailer` filling `/Encrypt` and
`/ID` from an older trailer). ADRs 1040, 1161, 2962, 3241, 3283 and 3309 state decisions this
review takes as settled: `/Perms` over `/P`, a derivative's protection asked for and never
inherited, and an unverified revision 6 block opening under `/P` (A953).

## Method

The standard came first: §7.6.1 to §7.6.7 whole from `doc/md/`, with Tables 20 to 28, §7.4.10, and
Table 15's `/ID`. Then the code was read by range against each algorithm's steps. Algorithms 1, 1.A,
2, 2.A and 2.B, 3 to 7 (the reading half), 8 to 10 (the writing half), 11 to 13, and §7.6.5.3's
digest were checked step by step. Every finding's sentence was re-read in `doc/md/`, and every code
location was read by this round.

## What holds

- **Every key derivation the standard prints**: the padding taken from the front of the pad
  string; the low-order bytes of `/P` and the object number; step (f)'s four `0xFF` from revision 4
  with `/EncryptMetadata` false; fifty re-hashes over the first *n* bytes in Algorithm 2 and over
  the whole digest in Algorithm 3; the 1-to-19 and 19-to-0 XOR counters; and the 16-byte
  comparison of `/U` from revision 3. Algorithm 2.B's loop condition is `round < 64 || last >
  round − 32`, counted after each round, and its remainder modulo 3 is exact. The owner branch
  is salted with the 48-byte `/U`.
- **`/Perms` and `/EncryptMetadata`**: decrypted as one ECB block, `adb` checked, bytes 0 to 3 as
  the flags and byte 8 as the metadata flag. Algorithm 10 writes the inverse with the upper 32 bits
  set. The metadata exemption applies only to the catalog's `/Metadata`, as Algorithm 2's NOTE 1
  says.
- **§7.6.2's exceptions**: the `/Encrypt` object by number; the cross-reference stream's data, and
  its dictionary's Table 5, 15 and 17 strings (Issue #784); members of an object stream, which are
  parsed from the decrypted carrier and never decrypted again; and a signature's `/Contents`,
  `/Type`-less dictionaries included. The writers apply the same exceptions in the same functions.
- **Crypt filters**: `/Identity` ignored in `/CF`; an undefined `/StmF` or `/StrF` refused (or
  `AESV3` at `/V` 5); `/EFF` defaulting to `/StmF`; `/AuthEvent` read; `/CFM /None` refused by name.
- **Public-key handlers**: the first matching recipient list governs, as Tables 23 and 27 say;
  SHA-256 for the 256-bit key, SHA-1 below it; per-filter keys for Table 27's second case; and
  `/StrF`'s own lists.
- **Writers never write a plaintext copy silently.** `split`, `merge`, `pages` and `optimize` warn
  with §7.6 when an encrypted source is written without `Protect`. `redact` refuses. `archive`
  records `file-structure/no-encryption` and carries the claim (`SourceProtection`). An encrypted
  output is `/V` 5 `/R` 6 at header 2.0, and the source's `/Crypt` stage is stripped (ADR 3682).
  The incremental update re-encrypts under the document's own key and carries `/Encrypt` forward.
- **Constant-time comparison**: the `/U`, `/O` and hash comparisons use `==`. No oracle exists to
  exploit: authentication is local, the attacker already holds the file and can test passwords
  offline, and no protocol answers a password attempt across a boundary. No finding.

## Findings

| id | severity | one line |
|---|---|---|
| P01 | high | Saving into an R2–R4 document with no `/ID` writes a fresh `/ID[0]`; Algorithm 2 step (e) then gives another key, and the saved file opens for nobody |
| P02 | medium | `/V` 4 with no `/Length` takes Table 20's 40-bit default, which applies "only if V is 2 or 3"; the `/V` 4 row fixes 128 bits |
| P05 | medium | `/R` 5 or 6 under `/V` < 4 decrypts every object with RC4 under the AES key, which gives noise; `/R` 2 ignores step (i)'s "always 5"; `/V` 0 and `/V` 3 are read as Algorithm 1 with no record |
| P06 | medium | `/AuthEvent /EFOpen` never triggers an authorization: the attachment is refused as "did not decode" and no password is asked |
| P03 | low | `incremental_update` writes a decryption-failed stream back as an empty, re-encrypted one, although `update.rs` says it refuses it |
| P04 | low | `/Crypt` is honoured at any position of `/Filter` and decrypted as if first; §7.4.10 requires it first |
| P07 | low | A collection's encrypted initial document is shown as a note; remote targets in the same state prompt |

**P01 is the one a fix round takes first.** The source is already non-conforming (Table 15 requires
`/ID` with `/Encrypt`, and the reader records `ENCRYPTION_ID_MISSING`). Even so, the update turns a
file this reader opens into one that nothing opens, and it does so on the person's own save. No
conforming `/ID` keeps the key, because Table 15 asks for byte strings of at least 16 bytes and the
key was derived from none. The choice between refusing that save and writing a short identifier is
put to the owner as `doc/questions/Q1223`.

## Fix groups, in order

1. **A — the incremental update keeps what it writes readable** (`pdf-syntax` `write.rs`): P01,
   P03.
2. **B — the encryption dictionary read as the tables state it** (`pdf-syntax` `crypt.rs`,
   `decoding.rs`): P02, P05, P04.
3. **C — authorization at the event the file names** (`viewer-core`, with a refusal kind that
   `decoded_stream_data` can report): P06, P07.

## Not read

§7.6.5.3's CMS layer below `pdf_pki::enveloped` (the recipient match and the key transport),
because the 2319 signature audit and ADRs 2802, 2809 and 3157 cover it. The confined protocol's
transport of a password. `pdf-archive`'s encryption judgements. The fuzz targets. §7.6.7 is
writer-side, and its reader consequence holds: a non-standard payload is refused by name and the
wrapper is shown.
