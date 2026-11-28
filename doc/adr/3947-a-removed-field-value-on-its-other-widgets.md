# 3947 — A removed field value on the field's other widgets

Session 2329. Status: **accepted**. Context: ADR 3725; review 2324 findings D03 and D04;
ISO 32000-2 Table 226, Table 230, §12.7.5.2.3, §12.7.5.2.4, Table 166.

## The decision

- Table 230's `/I` joins `/V`, `/RV` and `/DV` among the entries a field loses when the region
  takes its widget. With the kept `/Opt`, `/I` states the selected value exactly.
- When a button field loses `/V`, each of its other widgets whose `/AS` names an on state is
  written with `/AS /Off`, and the report names it. The clauses tie a button's appearance state to
  its value, and the value is gone.
- A text or choice field's other widget, outside the region, keeps its `/AP`: Table 166 has a
  writer include an appearance dictionary. Each such widget is named in a warning instead. ADR
  3725 leaves a copy outside the region to the reader, and this is that rule applied to an
  appearance.

## Not chosen

Replacing the kept widget's `/N` with an empty form would compose nothing and keep Table 166. But
the writer has no route yet for a new stream in the removal's object graph, and the warning
reports exactly what is in the file. Q1209 is not asked. A reader who wants that copy removed
redacts that widget's area too.
