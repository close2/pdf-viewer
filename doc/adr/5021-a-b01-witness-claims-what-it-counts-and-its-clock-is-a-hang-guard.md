# 5021 — A B01 witness claims what it counts, and its processor bound is a guard against a hang

Session 2602. Status: **accepted**. ADRs 4990, 4998, 4325, 4933, 4741; review 2496 B01.

## Context

Review 2496's B01 — a chain of 4096 fields whose `/T` is one shared 64 KiB string, so that the
bottom field's §12.7.4.2 name is 256 MiB as text — has a witness in each crate a name crosses:
`pdf-model`'s field table, page description and print verdict (`tests/hostile_forms.rs`),
`viewer-core`'s read-back (`tests/hostile_read_back.rs`), the commands a window sends
(`viewer-host`'s `tests/hostile_field_names.rs`), the C ABI (`viewer-ffi`'s) and the wire
(`viewer-confined`'s `protocol/tests/deep_names.rs`). Each ran its body in a child under
`hostile_shapes::Bounds` of one or two seconds of processor time. The stack's whole-workspace nextest
stretched `viewer-qt`'s sibling to 10.15 s against a 4 s bound, about 1 s alone: processor time
read on a saturated machine is not a property of the code, and ADR 4990 found the same of
`viewer-core`'s keystroke witness.

## Decision

None of these witnesses is about time. The defect each guards against is a name made as text,
which multiplies *bytes*: the memory witnesses' claim is the 64 MiB the counting allocator counts,
and `viewer-confined`'s — whose crate forbids the unsafe a counting allocator needs — is each
message's length against the shared partial name once and a few bytes a field or a level. So the
claim stays the count, and the processor bound becomes thirty seconds (a `HANG_GUARD` constant
where a file has several): a guard against a body that never ends, which no load reaches. `viewer-qt`'s
sibling is the orchestrator's change on the merge stack, the same thirty seconds.

## Consequences

Each witness still fails on its defect, and on the count: a `QualifiedName` whose clone writes its
text out, and a wire whose name table writes each name's text before its links, are the two plants
the record of session 2602 lists with the line each witness failed on. The witnesses whose defect is
a cost in steps rather than in bytes keep a clock (ADR 5022).
