# 2360 — A read-only field, a read-only annotation and a locked layer are the reader's to set

Session 2360, 2026-11-29. ADRs 4007 and 4008. Owner answer A1156 (Q1156 option 3, 2026-11-29);
review 2316 findings R01 and R02.

**ReadOnly (ADR 4007).** Table 227 bit 1 and Table 167 bit 7 are one operation,
`Operation::ChangeReadOnly` (`read-only`), four levels, `on` by default. `restriction::read_only`
states `FieldReadOnly` and `AnnotationReadOnly` from the view state (scripts' `readonly`, imports'
flags); `viewer_core`'s edit asks it beside the edit's own operation and carries out the stricter
verdict. `ViewState::reach_read_only` lifts the flags from `set_field`'s filter and from ADR 3413's
interaction gate where the level is not `on`; the log entry keeps whether a fill went past the
flag, so an undo after the level rose replays it.

**/Locked (ADR 4008).** `Operation::SwitchLockedLayer` (`locked-layer`), four levels, `off` by
default. `Command::SetGroup` asks `restriction::locked`; `on` refuses out loud, `ask` holds
`Held::Layer`, `warn` and `off` switch through `ViewState::set_group_past_lock`. `set_group` still
refuses for a caller with no level; `SetOCGState` is never asked. `Layer::Group::locked` is the
lock as the level stands, so every host's switch follows it unchanged.

**Hosts and ABI.** The rows enumerate `RestrictionPolicy::OPERATIONS`, now thirteen; the confined
and VFS wires carry codes 11 and 12; `QUORRA_RESTRICTED_READ_ONLY` (11) and
`QUORRA_RESTRICTED_LOCKED_LAYER` (12) are in the header, `RestrictedKind`, the header test and
WinUI's constants. No new entry point.

**Tests.** `viewer-core/tests/read_only_and_locked_levels.rs`: each of the three at the default,
`on`, `off`, `warn`, and `ask` answered yes and no; a fill past the flag surviving an undo after
the level rose. `headless`'s locked-layer test now states its level (`on`).

**Ledger.** 8.11.4.3, 12.5.3 and 12.7.4.1 stay `implemented`, notes and tests updated.

**Trap.** A gate script that goes on past a failed clippy, restarted, runs two nextests into one
log. Stop on the first failure, and kill the process group before a restart.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-model, viewer-core,
viewer-host, viewer-ffi, viewer-ui, viewer-confined, pdf-vfs, pdf-transform and conformance;
sandbox 0; nextest `--lib --bins --tests` of the same 6913 of 6915, the two (a quotation's clause,
a default's mark) fixed and passing in the conformance run; conformance 0 bar this record's own
gates paragraph, written after it; rustdoc `-D warnings --document-private-items` 0; fuzz
`check --bins` 0. Launch: `state.sh launch` queued 44 minutes behind the train's walk lock and was
stopped; the open path gains one flag set in `adopt`, and the merge runs `launch_path`.
