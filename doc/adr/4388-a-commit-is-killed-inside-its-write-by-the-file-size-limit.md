# 4388 — A commit is killed inside its write by the file size limit, not caught by polling

Session 2514. Status: **accepted**. Context: review 2488 finding X02; review 2395 F06; ADR 4207;
principle 1.

`a_commit_killed_while_it_writes_leaves_nothing_beside_the_document` busy-polled
`/proc/<child>/fd` for the replacement's descriptor and killed the child when it saw one. Whether
it saw one was a race between two schedulers, and a fast write could finish between two polls.

**Decision.** The child sets `RLIMIT_FSIZE` to 1 MiB and `RLIMIT_CORE` to zero, then commits an
update 4 MiB longer than the document. `SIGXFSZ`'s default action ends the process, so the kernel
kills it inside the replacement's `write`, with the replacement open, on every run. The parent
asserts that the child died of `SIGXFSZ`, then checks what it always checked: nothing beside the
document, and the document as it was. No poll, no retry, and no condition under which the
judgement is skipped.

**Cost.** The kill is the kernel's and not another process's. For the replacement's bytes the two
are the same death: the descriptor closes without the rename, which is the property under test.
