# 2485 — The small crates with the oldest audits audited

2026-12-03. This was a read-only audit of main at `c24e19005`. I worked in the worktree
`pdf-viewer-audit`. The subject was five small crates: `pdf-ccitt`, `inherited-descriptors`,
`viewer-display-link`, `corpus-classes` and `pdf-spec`. `pdf-ccitt` was read against ISO 32000-2
§7.4.6 Table 11 and ITU-T T.4/T.6. The rest were read for their `unsafe`, their descriptors,
their users and their stated responsibility. `give_back` was read on round 2465's branch.

The review is `doc/reviews/2485-small-crates-oldest-audits-audit.md`. Its findings are in
`doc/reviews/2485-small-crates-oldest-audits-audit/findings.json`: `2485-O01` to `O09`, 1 medium
and 8 low.

- **O01.** CCITT vertical mode accepts a1 == a0, so an invalid line decodes without a word.
- **O02, O03.** `corpus-classes` chooses a class from an error's sentence, so a §7.6.5 recipient
  document is "encryption unimplemented". An unreadable file, or a poisoned mutex, vanishes from
  the population.
- **O04, O05.** Three `define_class!` `unsafe` sites have no SAFETY comment, and the frame-rate
  comment inverts ADR 2857.
- **O06, O07.** `pdf-spec` says it validates, but only one census example reads it. Its doc
  writes counts, and the tree disagrees about one (3973 against 3983).
- **O08.** On the 2465 branch, a failing `give_back` drops the remaining strays through
  `OwnedFd::drop`, and the crate header names two items where there are three.
- **O09.** The ring copy's SAFETY comment argues byte validity, not the data race.

What holds: every Table 11 parameter and the concealment match the clause. The pixel count is
bounded before packing. Each `unsafe` in `inherited-descriptors` states its invariant, and no
descriptor is leaked or closed twice. The display link starts no thread.

Earlier findings (2038, 2307, 2312, 2315, 2317, 2365, 2387, 2474) were not filed again. Nothing was
fixed, and no question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code: it added one review, its findings file and this record. No gate ran (0 of 0).
