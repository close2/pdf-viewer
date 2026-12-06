# 4762 — A placed control's name is made when it is shown, and for an assistive technology while one listens

Session 2569. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 0630, 4044, 4693;
ISO 32000-2 §12.7.4.2 and §14.9.3.

## Context

ADR 4693 left the hosts' controls holding the text of their fields' names: viewer-gtk set each
control's tooltip as text and gave each signal closure the qualified name as a `String`, and
viewer-qt described every control to its window with the name and the tooltip as text on every
update. A name joins every ancestor's partial name, so on B01's chain (4096 fields, each `/T` one
64 KiB string) each host made `d²/2` partial names — about 512 GiB — to place one page's controls.

GTK hands a tooltip set as text to an assistive technology as the control's description, and the
Qt window set the same text as the accessible name, because §14.9.3's name is how a field is
identified "in a user-interface" and an assistive technology is one.

## Decision

1. **The signals carry the field tree's link.** viewer-gtk's `FieldChange` holds a
   `QualifiedName`; the host writes its text where it sends the command the change addresses
   (`Edit::SetField`, `CommitField`, `CancelField`, `OpeningList`), one name per thing a person did.
   viewer-qt's signals already carried a control's index.
2. **A tooltip is asked for when it is shown.** viewer-gtk sets `has-tooltip` and answers
   `query-tooltip` from the closure's `FieldName`; viewer-qt's `QtControl` says only whether the
   control has a name (`named`), and the window's event filter answers `QEvent::ToolTip` with
   `Host::control_name`.
3. **An assistive technology is given the name as text while one is listening.** viewer-gtk sets
   the accessible description where its accessibility bridge is attended
   (`viewer_accessibility::Bridge::attended`) and places its controls again when that changes;
   viewer-qt names its controls where `QAccessible::isActive()` and again when an
   `ActivationObserver` hears one start. Neither toolkit asks a widget for its accessible text at
   the moment an assistive technology reads it, so this is the nearest to "when it is shown" an
   assistive technology can be served.

## Consequences

Placing B01's 4096 controls makes no name text: viewer-gtk's witness places them in about 1.1 s at
a high-water mark of 174 MB (the whole test process, GTK included), where the tooltip alone made
the 64-level chain 510 MB and 0.53 s; viewer-qt describes them with no text. With an assistive
technology listening, each control's name is written once as it is placed, which on B01 is the
quadratic again — a reader asked to identify every field of that chain is told what the file holds.
A GTK window whose bridge is attended after its controls were placed names them at the next frame,
not at the moment of attachment.
