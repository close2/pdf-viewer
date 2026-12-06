# 4790 — Paper holds every widget's appearance, whoever draws the widget on the screen

Session 2573. Status: **accepted**. ADR 4337 point 1; ADR 1357 (delegated widgets); RFC 0017 §0;
review 2573; ISO 32000-2 §6.3.2.2, §12.5.3, §12.7.4.3.

## Context

`quorra-gtk` and `quorra-qt` lay their own controls over a page's fields and tell the core so
(`Command::Delegate(WidgetAppearances::Delegated)`); the interpreter then leaves out each delegable
widget's appearance, §6.3.2.2's "unless otherwise instructed". The print operation set
`Purpose::Print` on the same view and left the delegation in force, so a filled form printed from
either window came out with every text field, choice and check box blank — pdfium issue 932, the
owner's "omitted text of input fields". `pdf_model::printed::check` found each one `Missing` and the
window said so on its status line after the sheet was spooled.
`a_window_drawing_its_fields_in_controls_prints_their_values` failed first with `Missing`.

## Decision

The interpreter delegates widgets only under `Purpose::View`. Under `Print` and `Export` the
delegated set is empty, in `pdf_model::content`, where every route meets it: a sheet or an exported
file has no control standing in a widget's place, so the appearance is the field.

## Consequences

While a print operation runs, the window's own pages are interpreted for paper too (ADR 1180), so
the appearance is drawn under the window's controls until the job finishes — the same page the
printer gets. Export (`Purpose::Export`) gains the fields it lost in the same way.
