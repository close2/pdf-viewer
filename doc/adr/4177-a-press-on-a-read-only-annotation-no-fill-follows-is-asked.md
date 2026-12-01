# 4177 — A press on a read-only annotation that no fill follows is asked

Session 2435. Status: **accepted**. Context: `doc/questions/A1376` (Q1376 option 2, the owner,
2026-11-29); ADR 4007; ADR 3413; ISO 32000-2 Table 167 bit 7; `CLAUDE.md` principle 3.

## The decision

At `ask` and `warn` for `Operation::ChangeReadOnly`, the interaction gate lets a read-only
annotation respond (ADR 4007), and for a widget the fill that follows is asked. A press on any
other read-only annotation — a link, a markup annotation's window — has no fill after it, so it
went ahead without a word. Now `Viewer::pointer` asks the reader's level on the press itself:

- `ask` holds the whole click as `Held::Press { annotation, page, at }`: nothing is pressed,
  raised or followed until `Command::Answer`. A `yes` releases the click where it was aimed
  (`Viewer::press_granted`: §12.5.1's exhibition, Table 197's `/D` and `/U`, the link); a `no`
  forgets it. The `yes` acts only on the document in front, the one the point was on.
- `warn` says `Event::Warned` before the press goes ahead.
- `on` is unchanged — the gate withholds the annotation (ADR 3413) — and `off` is silent.
- Widgets keep ADR 4007's single question, on the fill.

## Cost

At `ask`, an annotation's `/D` and `/U` actions run on the answer rather than with the button, and
the down appearance is not shown while the question stands.
