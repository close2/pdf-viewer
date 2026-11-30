# 4107 — XFA's read holds one packet tree at a time, and each name once

Session 2418. Status: **accepted**. Restates the read's figures in ADR 4099 sections 2 and 3 for the
example's unit; ADR 4099's decision stands, and its gate-child figures are not re-run here. Context:
`CLAUDE.md` principle 2 and its rule on the tension between 2 and 4; ADRs 0910, 3918, 4055, 4099;
`doc/todo/78` section 6. Cites no clause: nothing the read keeps or returns changed.

## 1. Where the read went

`xfa::merged` (`--only merge` of `crates/pdf-model/examples/xfa_merge_cost.rs`), release build of
`9a6edb2bb`. Instructions are callgrind's, `RAYON_NUM_THREADS=1`, inclusive, in millions; memory is
DHAT's live bytes at the read's high-water on `xfa_dhl_shipment`.

| phase | dhl | imm1344e | issue13679 | bug1718740 |
|---|---|---|---|---|
| whole read | 314.0 | 179.6 | 171.5 | 107.8 |
| Flate decode of the packets | 63.9 | — (stored unfiltered) | 20.6 | 9.4 |
| `xmlparser`'s tokenizer | 113.1 | 68.6 | 55.8 | 31.0 |
| `malloc` + `free` | 63.1 | 52.6 | 49.6 | 38.7 |
| of `free`, the element list's drop | 31.2 | 25.0 | 16.4 | 12.3 |
| references expanded into text | 12.0 | 17.6 | 6.2 | 3.4 |
| the template read into containers | 4.4 | 2.5 | 3.2 | 2.9 |

At dhl's high-water, 26.7 MB live: the template packet's tree 19.4 (its element list 7.0, 150 000
small allocations of names, attribute lists, values and children 9.1, element text 3.3), the decoded
template 4.1, a copy of it as the packet's text, the raw stream 1.0. The template is 4.3 MB: 1.9 MB of
scripts, 0.5 MB of images, 26 615 elements, 32 647 attributes and 9 060 processing instructions.
The merge itself is under 2 % of every column.

## 2. The cuts

Each figure is the example's unit, the anonymous high-water above what was allocated before the read
(ADR 4055), median of five `--only merge` processes, and the instruction count; the bimodal spread of
one process is up to 1.3 MiB, so a cut under that is read on its instructions or DHAT's bytes.

1. **One tree at a time, and no text a reader does not splice.** The template's tree is dropped once
   its containers are read, before the `datasets` packet is parsed; the template, `config` and
   `localeSet` packets are parsed without a copy of their text. dhl 27.0 → 23.0 MiB and −10 %
   instructions; imm1344e, whose `datasets` packet is 482 kB, 21.3 → 12.9 MiB. `Resource::read`
   records the template's repairs, and refuses a missing template element, after the datasets
   packet parses, the order they had. Test: `the_array_form_merges_as_the_stream_form_does`.
2. **A name is one shared allocation.** Local, qualified and attribute names are handed out by a
   table for the parse's life; an end tag is matched without spelling it out. dhl 23.0 → 19.7 MiB
   and −5 %; issue13679 16.7 → 12.8 MiB. Test: `a_name_is_held_once_however_often_it_is_spelled`.
3. **No spare capacity in an element.** A start tag's attributes go into a list of their number, and
   a closed element's text is shrunk to its length. dhl 19.7 → 18.1 MiB, the others 1.0 to 1.2 MiB,
   instructions flat. Test: `an_element_holds_no_spare_capacity`.
4. **An unprefixed element is one lookup.** −3 to −5 % of instructions, memory flat. Covered by the
   test of cut 2.

Tried and taken out: sizing the element list from a count of `<`s, and each children list at its
length after the parse. Neither moved the high-water (glibc grows a large block with `mremap`, so a
doubling never held two copies resident), and the count cost 3 % of the instructions.

## 3. After

Nine processes of each, the release build of the final source against `9a6edb2bb`'s, interleaved;
anonymous high-water above the open in MiB (median, and the lowest), instructions in millions:

| document | before | after | instructions |
|---|---|---|---|
| `xfa_dhl_shipment` | 27.08 (26.72) | 18.12 (17.56) | 314.0 → 262.4, −16 % |
| `xfa_filled_imm1344e` | 20.36 (20.05) | 11.72 (10.19) | 179.6 → 146.7, −18 % |
| `xfa_issue13679` | 16.66 (16.37) | 13.14 (11.40) | 171.5 → 140.7, −18 % |
| `xfa_bug1718740` | 13.39 (13.15) | 10.00 (9.82) | 107.8 → 88.0, −18 % |

The file read, open and merge together, the file's pages dropped before each as the launch gate
drops them, on dhl: 74.4 ms → 57.3 ms median, 65.0 → 55.0 at the fastest, at loads of 20 to 60.
That is inside `bring_up_ms`'s band of 43.9 .. 65.3 where it was above it, but it is the example's
clock, not the gate child's timeline ADR 4099 read. What is left is the tokenizer, 43 % of dhl's
read, and the Flate decode, 24 %, which no change to this module reaches.

## 4. The decision

The read keeps what it kept and returns what it returned. It holds one packet's tree at a time, each
name once, and no list or string longer than its contents. Whether the read now ends before the
device on the gate's own children is the wiring round's to run, as ADR 4099 section 4 owes; the
`peak_anon_mib` band it restates should come out near the figures of section 3 above page one's own.
