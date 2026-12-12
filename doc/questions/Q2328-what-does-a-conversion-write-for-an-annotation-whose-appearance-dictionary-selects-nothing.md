# Q2328 — What does a conversion write for an annotation whose appearance dictionary selects nothing?

Source: round 2827; round 2824's "left" item (2); ADR 6797's last paragraph; ADR 3359; `doc/questions/A48`, `A694` item 3.
Status: **open** — answered when `A2328-what-does-a-conversion-write-for-an-annotation-whose-appearance-dictionary-selects-nothing.md` exists beside this file.

## What was found

Round 2824 left three census sources refused "for a subdictionary with no `/AS`", and called them
toggles. **None is a toggle**, and only one lacks `/AS`. Read again at 2b under `as-if-printed`:

| file (`doc/veraPDF-corpus/`) | the annotation | refused at | what this reader draws |
|---|---|---|---|
| Isartor `6-5-3-t04-fail-d` | a `Stamp`; `N` is `<< /Off … /On … >>`; no `/AS` | `normal-appearance-shape` | nothing: "/AP states appearances by state and no /AS names one, which Table 166 requires there" |
| Isartor `6-5-3-t04-fail-b` | a `Stamp`; `/AP` holds `/D` and `/R`, no `N` | `appearance-dictionary-holds-only-normal`, `normal-appearance-shape` | nothing: no normal appearance, and §12.5.6.12's icon is a recommendation |
| PDF/UA-2 `8.9.2.4.10-t01-fail-a` | a `FileAttachment`; `N` is a subdictionary; `/AS /Name` names no state in it | `normal-appearance-shape` | nothing |

Page 1 of each, drawn at 72 dpi with and without annotations, is the same picture to the byte. Each
file breaks ISO 32000-2 §12.5.2's Table 166: `/AS` is required where `/AP` holds a subdictionary
(`fail-d`), `/AS` selects a stream that is not there (`fail-a`), or Table 170's required `N` is
missing (`fail-b`). Not one is a widget, so ADR 6797's `/V` route (a field that is the widget alone)
reaches none of them.

## Why it needs the owner

Two answers already given point different ways. A48: "state an interpretation the standard defines;
never fill in an absence", and choosing `/Off` or `/On` for `fail-d` fills one. A694 item 3: "if the
input is bad … we will just bake something into the pdf representing the state we currently show",
and what this reader shows here is nothing. ADR 3359 took A694's road for an annotation with no
`/Subtype`, and kept the refusal for "an annotation with a type and no appearance", because this
viewer may construct one. These three have a type, and this viewer constructs nothing for them.

## The question

What does a conversion write for an annotation whose appearance dictionary selects no stream?

- **(a) Refuse, as now.** Cost: the three files, and every file like them, are not converted under
  any profile; the report names the row.
- **(b) Choose a state.** The off state where the subdictionary holds `/Off` (`fail-d`), and a
  field's `/V` where the annotation is a widget that is its field alone (none of the three is; it
  would reach a check box with no `/AS`). Cost: a name nothing in the file states, A48's forbidden
  half; the page shows a mark no reader showed before, so the archive and the window disagree;
  `fail-b` and `fail-a` stay refused (no `/Off`, no `N`).
- **(c) Bake what the window shows: nothing.** The annotation stays, with its `/Contents`, its
  popup and its place in any structure tree; its `/AP` becomes `<< /N s >>` with `s` an empty form
  XObject over its `/Rect`, and the states nothing selected (and `fail-b`'s `/D` and `/R`) are
  dropped, named in the report and in `xmpMM:History` under a named loss, for instance
  `unselected-appearance`. Cost: the producer's unselected streams leave the file, so a person who
  could have repaired the `/AS` by hand loses the material; a reader that guesses a state shows
  something the archive no longer can.

**Suggested answer: (c)**, granted by both shipped profiles, since the window draws nothing and
both promise to keep what it draws. It invents no mark and chooses no name, so it keeps A48's line;
it is A694 item 3's rule applied to a typed annotation, which ADR 3359 left open.

**Meanwhile** the three stay refused, by the sentences quoted above. Nothing was built for this.
