# 4942 — The appended page lists an unmapped structure type

Session 2592. Status: **accepted**, built in `pdf-transform` (`archive/statement.rs`'s
`unmapped_entries`, `recovered::Stated::unmapped`, `config.rs`) and `doc/profiles/`. Context: ADR
4815 (the loss), ADR 4919 (its profiles and its left item); `CLAUDE.md`'s first amendment ("facts
computed from the file and a fixed vocabulary naming the requirement and the loss").

## Decision

1. **One entry a type.** The lowering's reading of the source (`lowering::Lowering::unmapped`) is
   the fact: the type as the element's `/S` spells it (escaped as every name on the page is) and how
   many elements are of it — the two the report's line and `xmpMM:History` already name it by. The
   requirement is `file-structure/file-header`, whose rewrite takes the loss, with its citation and
   `asks` from the table, and the loss's line is a constant of the program.
2. **Listed last**, after the rebuilt structure and the pages not held: like them it belongs to no
   row's step, and the page's record names it by the loss word. It is composed before the header's
   decision is taken, so it is listed only where that decision will take it — the header
   `version_for` writes is a PDF 1.7 one and the lowering keeps an unmapped type, the same two
   conditions the decision reads — and the profile asked it stated.
3. **`[profile] unmapped-structure-type = "append-statement"`** reads as `recovered-structure`'s
   key does: taken and stated (`Authorisations::unmapped_structure_type_stated`). It was an error
   while no entry existed (ADR 4919).
4. **`no-data-loss` and `state-every-loss` take it with `append-statement`**: each states every loss
   it takes, and the element and its namespace are kept, so what goes is a PDF 1.7 reader's reading
   of a type. Level A refuses it whatever a profile says.
