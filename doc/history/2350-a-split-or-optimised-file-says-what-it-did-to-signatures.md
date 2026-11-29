# 2350 — A split or optimised file says what it did to signatures, every catalog key has a stated fate, and a rewrite keeps its first identifier

Session 2350, 2026-11-29. ADRs 3969 to 3972. Review 2335 findings J02, J03, J08, J10, J11, J12
and J04's warning half. J01 waits on Q1227, and no verb changes which fields it carries.

**J02, J10.** `pdf_transform::signatures` is now the one rule for `split`, `merge`, `pages` and
`optimize`. Each signed field crosses without its `/V` and a warning names it. `optimize` also
removes `/Perms` and says so; it does not refuse (ADR 3969). Table 225's bit 2 is cleared where
no signature is left. `split`'s and `optimize`'s output used to carry every signature with a
stale `/ByteRange`, and bit 2 survived every merge.

**J03, J11.** `split` and `merge` warn by difference against their own finished catalog, so a key
on no list is named too. `NOT_CARRIED` keeps the reasons. A unit test in each module puts each
Table 29 key on exactly one list, and an integration test gives a catalog all 32 entries.
`split` carries `/URI`, `/Extensions` and `/NeedsRendering`. `merge` takes `/URI` and
`/Extensions` from the first source and names a later source's differing first-wins value.
`/AF`, `/AA`, `/OpenAction`, `/PieceInfo` and `/DSS` are named, not carried (ADR 3970).

**J08.** `Assembly::set_permanent_identifier` and `serialize::permanent_identifier` are new.
`optimize` (linearised or not), `pages` and both archive writers keep the source's `/ID[0]`.
`split` and `merge` write `[d d]`. `merge::write` takes `Identity::NewDocument` or
`Identity::SameDocument`. `archive/decision.rs`'s sentence is now true, and §14.4's ledger note
says which verb writes which case (ADR 3971). Output encryption is revision 6, so no key moves.

**J12, J04.** `split` names each name-tree entry it drops outside `/Dests`, by category and key.
`merge` warns each source whose drawn appearances a unioned `/NeedAppearances` puts in question.
The construction J04 asks for is G1's (ADR 3972).

Every test is in `pdf-transform/tests/whole_file_rewrites.rs`, plus one in
`pdf-syntax/tests/serialize.rs`, and each reads the written file back. Nine of the ten first
tests failed before the fix; the tenth, `[d d]` for new documents, held already. The J12 and J04
tests were written after their fixes and seen to fail with the fixes planted out. qpdf
`--check` passes on the CLI's output; a linearised one's page-0 hint count is 3 to qpdf's 2,
signed or not.

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`-p pdf-transform -p pdf-syntax -p
conformance`) 0; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the three 0, 2459
passed, against the empty manifest; `cargo test -p conformance` 0; rustdoc `-D warnings
--document-private-items` 0; `cd fuzz && cargo check --bins` 0; `state.sh --round 2350
launch` 0, 37 figures banded, 0 outside.
