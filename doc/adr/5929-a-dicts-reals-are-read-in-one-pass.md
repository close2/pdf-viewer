# 5929 — A DICT's digitless reals are read in one pass, each Private DICT once

Session 2715. Status: **accepted** and **built**. Context: Adobe Technical Note #5176 §4 (DICT data);
ADR 3426 (`digitless_reals`); review 2492 finding U08, gathered by review 2498's R08.
Code: `crates/pdf-font/src/cff_reals.rs` (`read_reals`, `digitless_reals`).
Test: `pdf-font` `cff::reals::tests::a_dict_of_many_reals_before_one_operator_is_read_in_one_pass`.

## Decision

`read_reals` walks the tokens once from the end, carrying the operator that follows, where each real
searched forward for it: 2^18 reals before one operator took 66.8 s on `main` and 44 ms here. A Private
DICT that several Font DICTs of an `FDArray` locate at the same bytes is read once, so its reals are
reported once: they are the same bytes, and reading them per Font DICT multiplied the work by the
array's length. That changes a count only where Font DICTs share a Private DICT, where the old count
named one real several times; the archive validator's message states the count.
