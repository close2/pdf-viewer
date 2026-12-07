# 4990 — The deep-field witness counts what the keystrokes hold, not how long they took

Session 2598. Status: **accepted**. ADRs 4933, 4325, 4830; review 2496 B01.

## Context

`viewer-core`'s `hostile_field_commands` types twenty-four characters into a field sixty-four levels
down B01's chain, whose name is 4 MiB, and bounded the child at 64 MiB and two seconds of processor
time. At a load of about 230 it took 2.01 s (1.07 s alone) and failed: processor time read on a
saturated machine is not a property of the code, and B01 is about memory — a name carried as text is
held once a keystroke.

## Decision

The witness counts the bytes held live after the twelfth keystroke and after the twenty-fourth, and
the second half may add less than one name; the 64 MiB ceiling stays. The processor bound becomes
thirty seconds, a guard against a body that never ends and not a claim about speed. Memory counted by
the counting allocator is the same number at any load: alone the second half added 2 178 bytes over
10 187 673 and the peak was 13 269 803; with sixteen busy loops on the child's two processors, 1.26 s
of processor time and 11.7 s of wall clock, the same three numbers.

A regression still fails it: the name held as text a keystroke dies at the ceiling, and one name held
once in the second half — which the ceiling does not see — fails the count with 4 196 545 bytes.
