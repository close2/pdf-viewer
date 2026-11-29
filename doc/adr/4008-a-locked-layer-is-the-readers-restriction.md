# 4008 — A locked layer is the reader's restriction, `off` by default

Session 2360. Status: **accepted**. Context: `doc/questions/A1156` (the owner, 2026-11-29); review
2316 finding R01; `CLAUDE.md` principle 3; ISO 32000-2 §8.11.4.3 Table 99 `/Locked`.

## The decision

Table 99's `/Locked` ("the state of a locked group cannot be changed through the user interface of
an interactive PDF processor") is `pdf_model::restriction::Operation::SwitchLockedLayer`, word
`locked-layer`, four levels and `off` by default like the other restrictions.

- `restriction::locked(view, group)` states `Restriction::LayerLocked` for the configuration the
  view has applied. `viewer_core`'s `Command::SetGroup` asks it: `on` refuses **and says so**
  (R01's silence is gone), `ask` holds `Held::Layer`, `warn` switches and says so, `off` switches.
  A switch that goes ahead is `ViewState::set_group_past_lock`.
- `ViewState::set_group` still refuses a locked group, for a caller with no level.
  `Action::SetOcgState` is never asked: Table 99 lets a processor change states "by means other than
  the user interface", and a document's own action is not the reader's interface.
- `Layer::Group::locked`, which every host builds its switch from, is the lock **as the reader's
  level stands**: `true` only at `on`. GTK's insensitive switch, Qt's sentence, WinUI's disabled box
  and the C ABI's `quorra_panel_action` therefore follow the level without a change of their own.

The C ABI carries it as `QUORRA_RESTRICTED_LOCKED_LAYER` (12).

## Cost

A document that locks a layer has it switchable by default, which is the owner's default for every
restriction a document asserts over its reader.
