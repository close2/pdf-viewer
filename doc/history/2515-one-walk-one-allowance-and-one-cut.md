# 2515 — One walk, one allowance and one cut

2026-12-03, worktree `pdf-viewer-lane4`, on main at `445793a3f`. Review 2498's fix group F1:
constructions C6, C5 and C2, then R01's sites.

**The owner had answered both questions the brief called open.** A1743 agrees a generous work
allowance with typed cuts on host-side reads; A1746 chooses option 1, cuts on ADR 3477's channel
as their own family with the closing gate extended. So both are built, and the host sites Q05,
Q06, D01 and B02 are ported under A1743 rather than waiting.

- **C6** (ADR 4394): `pdf_syntax::Allowance`, a figure and a `BoundClass`; a refused charge is a
  `Cut` and spends nothing. First instances: forms' `/EmbeddedFDFs` files and bytes, pdf-colour's
  function tree. Both figures kept.
- **C5** (ADR 4393, 4397): `BoundClass`, `Cut`, `bound_classes!` and each crate's `BOUNDS`;
  `Document::record_cut` and `cuts` beside the repairs. `pdf_archive::repairs::CUTS` reads every
  bound as "not fully read"; `Report::cuts` lists them and the verdict ignores them. The gate in
  `repair_classes.rs` reads every `bound_classes!` block.
- **C2** (ADR 4395, 4396): `pdf_syntax::walk::Walk`, modes `Once` and `Paths`, cycle, depth
  guard, node allowance before resolving, `remembered` memo, `end` records the cut.
  `WALK_ENTRIES` = 2^20, A1743's figure.

**R01 sites.** Ported, each test failing on main (killed at the harness deadline, or `TooDeep`
for the self-naming `/VE`) and passing after: Q05 `/Order`, Q06 `/VE` gathering, Q07 `/VE`
evaluation with a memo, D01 a structure destination's page (`hostile_walks.rs`), B02 the FDF
`/Fields` tree (`hostile_forms.rs`), U14 the `/UseCMap` chains (`pdf-font` `hostile_cmaps.rs`:
a cycle is a new repair class, the depth a cut). Left: L06 (the DeviceN parse needs a walk
threaded through `ColourSpace::parse_under`), D02, D04, D05 (`tree.rs` takes a resolver, not a
document), D06; N13 stays a site fix. The private depth counters of the six readers are gone.

No ledger row moved: §7.10.4, §8.11.2.2, §8.11.4.3, §9.7.5.3, §9.10.3, §12.3.2.2 and §12.7.8.3.1
were already `implemented`. No question.

**Gates.** fmt check exit 0 and clippy `-D warnings --all-targets` exit 0 over `-p pdf-syntax -p
pdf-font -p pdf-colour -p pdf-model -p pdf-archive -p pdf-transform -p conformance`. The worker
build exited 0. nextest `--lib --bins --tests` of the six library crates under `xvfb-run -a` ran
6504 tests: one failed, `forms_data::tests::a_kids_cycle_terminates`, whose 64 copies of a field
met beneath itself are now one (the test states the walk's reading); its rerun passed, so the
failures equal the manifest's 0. `cargo check --workspace --all-targets` exit 0; `fuzz` check exit
0; rustdoc `-D warnings --document-private-items` of the six exit 0. `cargo test -p conformance`
named two defects, both fixed: two widenings unmarked for the repair census, and this paragraph.
