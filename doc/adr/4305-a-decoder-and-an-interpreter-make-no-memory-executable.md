# 4305 — A decoder and an interpreter make no memory executable

Session 2465. Status: **accepted**. Context: audit 2466's B02 (`doc/reviews/2466-confinement-boundaries-audit.md`,
on its own branch); ADR 1608 (the script worker refuses `PROT_EXEC`); ADRs 4060 and 4303 (the thread
rule both profiles now share); ADR 4283 (`zune-jpeg`, which carries `unsafe` of its own, runs in the
decoder's worker).

## Context

`Profile::Decoder` and `Profile::Interpreter` share `PERMITTED`, which admitted `mmap` and `mprotect`
for every argument. So a corrupted heap in either worker could map memory executable, or make memory
it had written executable. The script worker's profile already closed both routes (ADR 1608). The
decoder gained threads and a descriptor in session 2465, and it decodes `DCTDecode` with a codec
that has `unsafe` code.

## Decision

Both profiles admit `mmap` and `mprotect` only where the protection, argument 2 of each, has
`PROT_EXEC` clear (a `Dword` `MaskedEq`, as the script's rule is). The allocator, a thread's stack
guard and the decoder's region all ask for read and write protection only, and nothing in either
worker compiles code.

## Consequences

`neither_a_decoder_nor_an_interpreter_makes_memory_executable` (`pdf-sandbox` `confinement.rs`)
holds four kills: an anonymous mapping asked for `PROT_READ | PROT_EXEC`, and a written mapping made
executable by `mprotect`, under each profile. It failed first, on the decoder's executable mapping,
which the old list permitted. The interpreter's own suites (`viewer-confined`) ran in the round's
nextest with this rule in place.
