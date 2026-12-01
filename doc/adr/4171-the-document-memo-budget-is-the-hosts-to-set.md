# 4171 — The document memo's budget is the host's to set

Session 2434. Status: **implemented**. Context: ADR 3999 (the memo, `MEMO_BUDGET`); ADR 0256 (the
owner's word on memory kept for speed); ADR 0374 (`RASTER_BUDGET`); `doc/questions/Q1283` and the
owner's answer `A1283` (option 3).

## Context

Each open document keeps, across its pages, the rasters it decoded and the colour profiles it
parsed, under a 64 MiB bound (`pdf_model::content::MEMO_BUDGET`, ADR 3999). The owner kept 64 MiB
as the default and asked that a host can lower it or turn it off: a low-memory host, or one holding
many documents open, spends its memory differently.

## Decision

- **The budget is a value the memo reads, shared with the `FontCache` that made it.**
  `FontCache::set_memo_budget(bytes)` stores it in an `Arc<AtomicUsize>` the memo holds a clone of,
  so a setting made before the memo exists reaches it when it is made, and one made after reaches
  it at once. Setting it makes no memo: "made on first use" stands, and page one pays an atomic
  store. A lowered budget evicts least recently used entries before the call returns; zero empties
  the memo and admits nothing afterwards (`admits`: never under zero, never past the budget whole).
- **One command, `viewer_core::Command::MemoBudget(bytes)`**, applied to every open document and,
  through `Viewer::adopt`, to every one opened afterwards — `Command::Restrict`'s rule. It crosses
  the confined wire (`MEMO_BUDGET`, code 61), because the worker interprets the pages.
- **One word for every window, `--document-memo <MiB>`** (`viewer_host::policy::DOCUMENT_MEMO`),
  read by `ReaderWords`, so `quorra`, `quorra-confined`, `quorra-gtk`, `quorra-qt` and the C ABI's
  window take it alike; `ReaderWords::commands` sends `Command::MemoBudget` seventh, with the default
  where the word was not typed. Whole mebibytes, `0` for none; anything else is refused by name.
- **The C ABI**: `QUORRA_READER_DOCUMENT_MEMO` (9) for `quorra_settings_reader`, and
  `quorra_document_memo(viewer, size_t bytes, events)` for a session.

## Consequences

The default is unchanged, so `launch_path` and `turn_path` read the same population: the launch
sends one more command before the first open, whose handling is a store. Under a budget of zero a
turn inside a document whose pages share an image decodes it again (ADR 3999 has that figure); what
a page draws is the same under any budget, which `a_memo_budget_of_zero_holds_nothing` asserts.
No toolkit window has a settings page for it; the word is how a person states it.
