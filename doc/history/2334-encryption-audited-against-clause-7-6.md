# 2334 — Encryption audited against clause 7.6

A read-only round on main at `6efcad871` that built nothing; worked in the worktree
`pdf-viewer-audit3`. It audited the standard and public-key security handlers, the crypt filters,
§7.6.2's exceptions and the three writers that encrypt or decline to, against ISO 32000-2 §7.6
and principle 3. The review is `doc/reviews/2334-encryption-audit.md`, and its findings are in
`doc/reviews/2334-encryption-audit/findings.json`: 7 findings, 1 high, 3 medium and 3 low.

- **The most serious is P01.** A save into a revision 2 to 4 document that has no `/ID` writes a
  fresh `/ID[0]`. Algorithm 2 step (e) then derives another key, and the saved file opens for
  nobody. How the save should answer instead is `doc/questions/Q1223`.
- **P02 and P05.** At `/V` 4 with no `/Length`, the key is read at 40 bits, where Table 20's `/V`
  4 row fixes 128. `/R` 6 under `/V` 2 decrypts everything with RC4 into noise, and `/R` 2, `/V`
  0 and `/V` 3 are read by guess.
- **P06 and P07.** `/AuthEvent /EFOpen` never triggers an authorization, and a collection's
  encrypted initial document gets no password prompt.
- **P03 and P04.** The incremental writer empties a decryption-failed stream, and an out-of-place
  `/Crypt` stage is decrypted as if it were first.
- **What holds.** Every key derivation step, `/Perms`, the metadata exemption, all four §7.6.2
  exceptions, the public-key recipient order, and "never a silent plaintext copy" in every
  whole-file verb.

Reviews 2307 to 2333 were checked for overlap. None of their findings is filed again.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
