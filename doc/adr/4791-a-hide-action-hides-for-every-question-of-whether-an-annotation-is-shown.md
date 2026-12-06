# 4791 — A hide action hides for every question of whether an annotation is shown

Session 2573. Status: **accepted**. ADRs 4337, 4340; review 2573; ISO 32000-2 §12.6.4.11, §12.5.3.

## Context

§12.6.4.11's hide action sets or clears Table 167's Hidden flag. `annotation::displayed` applied the
clearing half only; the drawing pass applied the setting half by itself, before `displayed` was
asked. So `pdf_model::printed::check`, which asks `displayed`, asked a field widget a hide action had
hidden for its value, found nothing on the page, and named a loss that was not one — a silent job
refused a correct page. `a_widget_a_hide_action_hid_is_not_asked_for_its_value_on_paper` failed first.

## Decision

`displayed` answers `false` for an annotation a hide action hid, so both halves of §12.6.4.11 are in
the one function every caller asks.

## Consequences

The popup pass and the print check now agree with the drawing pass about a hidden annotation.
