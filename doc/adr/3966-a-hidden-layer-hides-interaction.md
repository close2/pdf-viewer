# 3966 — A layer that hides an annotation hides its interaction

Session 2349. Status: **accepted**. Context: review 2343 finding C02; ISO 32000-2 §8.11.3.3,
§8.11.3.1 NOTE 2, §12.5.3.

§8.11.3.3: "If an annotation contains an OC entry, it shall be visible for screen or print only if
the flags have the appropriate settings and the group or membership dictionary indicates it shall
be visible." The interpreter honoured it and drew nothing; `annotation::present`, the gate every
hit test, focus step and announcement shares, never read `/OC`. A link on an off layer was still
followed and changed the cursor, a widget on one still took focus and input, and `form::fields`
handed a host a native control over it, which showed the widget again.

An annotation the standard makes invisible is withdrawn from interaction the way §12.5.3's `Hidden`
withdraws one; §8.11.3.1's NOTE 2 says it of the pointer: "Tools to select and move annotations
need to honour the current on-screen visibility of annotations when performing cursor tracking and
mouse-click processing." (The review placed this NOTE in §8.11.4.5; it is §8.11.3.1's.) `AnnotationView::layers` carries the view's own optional content configuration —
the layer panel's and the actions' changes included, not the document's default — and
`annotation::hidden_by_optional_content` answers it beside the flags in `present`. `form::fields`
leaves such a widget out, so `delegated_widgets` does too and the interpreter reaches its `/OC`
test for it. A visibility expression past the bound or malformed is answered visible, as the
interpreter answers it, and the interpreter reports it. A caller with no view state (a hit test
asked of the file alone) asks no configuration and finds every `/OC` inert; that is the one place
the two can differ, and every interactive route passes a view.

Test: `optional_content::a_link_and_a_widget_on_an_off_layer_do_not_interact`.
