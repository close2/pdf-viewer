# 4159 — What a later revision did to usage rights is said beside them

Session 2431, a fix round. Status: **implemented**. Context: ADR 4058 (a certification read from
the signed revision, with what a later revision changed said beside it); ADR 4063 (usage rights
read from the signed revision, round 2406); round 2405's record, whose last paragraph names the
`/UR3` hole. ISO 32000-2 §12.8.1, §12.8.2.2.2, §12.8.2.3, Table 258, §12.8.6 Table 263.

## Context

Round 2405 left `/UR3` read from the current `/Perms`. Round 2406 (ADR 4063) had already closed
most of it: every revision's `/UR3` is found, the signature stays in the report after an update
drops the entry, and the changes are ranked against the rights the signed revision states. What
ADR 4058 does for a certification and ADR 4063 did not do for usage rights is *say* what the later
revision did. `viewer_core::notes` ranked against the signed revision's rights in silence, so a
reader saw a usage rights signature reported from a file whose catalog no longer names it, or one
whose dictionary a later update rewrote to grant more, with nothing saying either had happened.

## Decision

`Compared::of` reads, beside the signed revision's rights, whether that revision's `/Perms` named
the signature and whether the current one does, and keeps a `RightsRestated`:

- `NoLongerNamed` — the signed revision's `/UR3` named it, the current `/Perms` does not;
- `Restated` — the current file names it and states other Table 258 rights for it;
- `NoTransform` — the current file names it and states no UR transform;
- `StatedOnlyLater` — the signed revision states no rights for it and a later one does (ranked
  against the later rights, as ADR 4058 ranks a level stated only later: the stricter reading).

Its sentence is said immediately before Table 258's ranking, as `restated_sentence` is before
Table 257's. The dropped entry is tested before the rights, because a catalog that stops naming
the signature also stops stating what it granted.

Usage rights are a restriction the reader sets (CLAUDE.md principle 3): this reports them, and
nothing new is enforced.

## Consequences

Test: `notes.rs`'s `what_a_later_revision_did_to_a_usage_rights_signature_is_said_beside_it`
(failed on main at its first assertion; a control with nothing restated says neither sentence).
The rights are compared by `UsageRights`' equality, so a later revision that restates the same
rights in another order of array entries reads as restated only where the parsed rights differ.
