# 2418 — XFA's read holds one packet tree at a time, and each name once

A measure round on main at `9a6edb2bb`, in the worktree `pdf-viewer-lane5`. ADR 4107 is its record of
the profile and the cuts, and ADR 4099 gained a pointer line. ADRs 4108 to 4110 and Q1484 unused.

- **Profile.** `xfa::merged` under callgrind and DHAT, through `xfa_merge_cost --only merge`, on the
  four forms ADR 4099 tables. On `xfa_dhl_shipment` the tokenizer is 36 % of the instructions, Flate
  20 %, `malloc` and `free` 20 %, the template read 1.4 %, the merge under 2 %. At its high-water the
  template packet's tree was 19.4 of 26.7 MB live, beside the decoded template and a copy of it.
- **Cuts**, in `pdf-model`'s `xfa` module only: the template's tree dropped before the `datasets`
  packet is parsed, and no text copied for a packet nobody splices (dhl −4.0 MiB, imm1344e −8.4);
  names shared through one table a parse (dhl −3.4 MiB, −5 % instructions); attribute lists and
  closed text at their length (−1.0 to −1.6 MiB); one lookup for an unprefixed element (−3 to −5 %
  instructions). A pre-sized element list and children lists moved nothing and were taken out.
- **After**, nine processes each, interleaved: the anonymous high-water above the open falls 33 %,
  42 %, 21 % and 25 % (dhl 27.08 → 18.12 MiB), and the instructions 16 to 18 %. dhl's read, open and
  merge from a dropped page cache, on the example's clock: 74.4 → 57.3 ms median, now inside
  `bring_up_ms`'s band; the gate's children are the wiring round's to run (ADR 4099 section 4).
- Tests: one per cut where none covered it — `the_array_form_merges_as_the_stream_form_does`,
  `a_name_is_held_once_however_often_it_is_spelled`, `an_element_holds_no_spare_capacity` — and
  the module's merge tests unchanged.

No public type changed. `pdf-model` is on the launch path; the read is not wired onto it.

Ledger: no row moved. Nothing the read keeps or returns changed, so no clause was touched.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 on `-p pdf-model`; `pdf-sandbox --bins` 0;
nextest `--lib --bins --tests` of `pdf-model` and its XFA readers `pdf-formcalc`, `pdf-script`,
`pdf-script-worker`, `pdf-transform`, `viewer-core` and `viewer-host`, 6202 passed, none failed, and
`expected-failures-current.json` is empty for them; rustdoc `--document-private-items` of
`pdf-model` 0; `cargo test -p conformance` 0, 488 passed; the counted launch (`tools/state.sh launch`) 0, 37 figures banded, 0 outside. No fuzz check: no
public type changed.
