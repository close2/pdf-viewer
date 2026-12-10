# 2744 — A template's widgets are carried under the names `/Rename` decides

2026-12-10, `pdf-viewer-lane7`, `round-2744` on main `aad3e004f`; ADR 6157.

- **The clause** (§12.7.8.3.3, Table 252). `/Rename` fixes *which* fields are renamed — those
  whose names conflict with existing fields, and only under `true`, its default — and *what* the
  renaming achieves, uniqueness. "The Rename flag does not define a renaming algorithm", so the
  name is a choice, taken from the NOTE: a conflicting carried root's `/T` becomes
  `P<page>_<template>_<ordinal>_<T>` (page zero-based as Table 254 numbers pages; underscores,
  since §12.7.4.2 forbids a period in a partial name). Conflict is decided at the root, against
  the form's root names and every copy written before.
- **Built** (`view/writing/template_widgets.rs`). The save copies every annotation of an appended
  template page onto the new page, `/P` the new page, every field above a widget with it
  (`/Parent`, `/Kids` joined, kids on other pages dropped), appearance streams the producer's same
  objects; carried roots join `/Fields`, a copy of a `/CO` field follows it. `ViewState::served`
  records each appended page's templates and their flags; a layered page (ADR 2816) carries each
  template's annotations under its own flag. `false` writes copies under their own names.
  Six save tests; five failed first (`scratch/agent/r2744/failing-first.log`): one copy keeps its
  name, a template twice is two names, a document field's name is renamed, `false` twice is one
  name and two widgets, a hierarchy is renamed at its root; the `/CO` test was added after.
- **Left named, not carried**: the page's `/StructParents` and `/B`, an annotation's
  `/StructParent` — a parent-tree entry and element copies, or a bead threaded into an article,
  neither cheap; §12.7.7 forbids `/B` on a template anyway.
- **Ledger**: §12.7.8.3.3 `departed` before and after, now on one thing: the values a `/Rename
  true` template's `/Fields` state, which belong on copies that exist only in the save.
- **Owner audit files not edited**: `fdf_template_fields_audit.rs` still passes on the refusal.

**Gates.** `final.sh` (`-p pdf-model`, with the Windows lint added for tier 1) once on the final
source: fmt 0, clippy 0, bins 0, nextest 0 (3488 passed), rustdoc 0, Windows lint 0, audit
difference 0 against 0, conformance 100 on one test, a teaching walk naming the new file by a short
path; fixed, and conformance run alone after it: 0.

**Left**: the values a `/Rename true` template's `/Fields` state, on the renamed copies.
