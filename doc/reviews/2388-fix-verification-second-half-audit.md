# 2388 — Today's fix rounds verified, second half

A read-only audit of main at `14e5d9775`, worked in the worktree `pdf-viewer-audit4`. It built
nothing and ran no gate. It verified twelve fix rounds and owner-answer builds that landed on
2026-11-29: 2351, 2352, 2353, 2354, 2355, 2356, 2357, 2358, 2359, 2360, 2362 and 2376. For each it
read the round's record, its ADRs, the review findings or owner answers it built (their **Owes**
lines), the commit's diff, and the code at HEAD. It asked four questions of each. Does the fix close
every case its finding or Owes line describes? Did it add a defect: a silent path, a changed
default, a missed caller, or turn or launch cost? Is the ADR true to its clause or answer? Would
the new tests fail without the fix? Four fresh subagents each read three of the rounds. Every
medium and high finding below was then checked against the code at HEAD before filing.

The findings are in `doc/reviews/2388-fix-verification-second-half-audit/findings.json`, ids
`2388-Y01` to `2388-Y21`: **21 findings: 1 high, 10 medium and 10 low.** None repeats a finding
already filed under `doc/reviews/`.

## Rounds that hold

| round | what holds |
|---|---|
| 2351 | Review 2344's I01 to I05 and I08's illuminant. All four `mAB `/`mBA ` table shapes are evaluated in each direction. `lut16Type` reads legacy Lab. A grey curve is L\*/100 under Lab. An intent falls back in clause 8.10.2's order. The quotations are verbatim, and the refusal test fails on the old parser. |
| 2352 | The end-of-file rule (§7.5.5, ISO 19005-4 §6.1.3) and the stream-length rule (ISO 19005-2 §6.1.7.1) match their clauses. A lower letter fails a higher claim. The 8 KiB fallback is disclosed in ADR 3978. |
| 2355 | A conforming source whose trailer names a missing object is rewritten, and `/Info` is written only where it names a dictionary. A signed source is still copied byte for byte. |
| 2362 | F01, F03, F04, F05 and F08 are each closed. The header fallback inherits the step over stream data. The §7.3.8.1, §7.5.6 and §7.5.7 quotations are verbatim, and the added cost is on repair paths only. |

2358 holds apart from one low cost finding (Y08). 2354 holds apart from two low findings
(Y20, Y21).

## The findings

| id | sev | round | one line |
|---|---|---|---|
| Y19 | high | 2353 | H02 is built only for the core's `Event::Warned`. The host's own warn-level sentences still use `say`, so `/HideWindowUI` or full screen still hides them. These are embedded unpacking, remote documents, media hand-over (both windows), submit and fetch reply notes, and a launch hand-over. |
| Y13 | medium | 2360 | **A1156 built short.** The read-only level becomes a yes/no (`level != On`). At `ask` and `warn`, a press on a read-only annotation (a Link, a hover appearance, a widget's own action) goes through with no question and no warning. |
| Y14 | medium | 2360 | Missed caller: a script's `OCG.state` goes through `set_group`, which still refuses every locked group. At the default `off`, the reader can switch the layer by hand but a script cannot, and its report gives a reason that is now false. |
| Y01 | medium | 2356 | The import-data level and its question also catch a GoToE's Table 204 `/F` root file (`Purpose::TargetRoot`). The link is a go-to, yet it is asked about as "into its form", and `--import-data=refuse` disables it. |
| Y02 | medium | 2356 | The "read-only" signed-revision view refuses only `Edit` and `Save`. ResetForm, an answered ImportData (with template pages), a submission's response and scripts still change what is shown under the signature's name. |
| Y09 | medium | 2359 | The REQ-4.2-03 c) ii) freshness bound is applied to every certificate on the path. V1.2.1 sets it "for the signing certificate of the signature" only, so a CA's yearly ARL makes a conforming signature read as not qualified. |
| Y10 | medium | 2359 | **A1171 built short.** `id-etsi-sarc-realTimeReq` "as a host choice" exists only as the library call `Lists::under`, and no host or C ABI entry reaches it. REQ-4.5-01 i) is unbuilt. The round disclosed both. |
| Y11 | medium | 2359 | REQ-4.2-03 d) (`EndEntityAnchors::Unconstrained`) was applied to the reader's own verdict in `listed_or_local`, not only to the EU level. A listed signer certificate is reported valid with no validity or revocation check, and `RevocationMustBeGood` is waived for the zero-length path. |
| Y05 | medium | 2357 | **A1177 built short of "fixing L06's 23 unstated losses".** At a conditional site, `append-statement` is passed over, so `field-appearances`, `undecodable-stream`, `page-boundary`, `overprint-mode` and `press-assumed` can still be taken under `state-every-loss` with nothing on the page. A config test asserts the gap. |
| Y06 | medium | 2357 | **A1176 built short.** Its "content-stream implementation limits" is built for `q` nesting only. Over-long strings, names and reals, and over-wide integers in arrays or at `J`, `j` and `Tr`, are still refused at 2b, and the refusal sentence says they are photographed. |
| Y16 | medium | 2376 | Split still carries `/XFA` whole, so a hybrid form's `datasets` keeps the values of the fields A1227 prunes. The new tests check `/V` only. |
| the ten lows | low | various | Y03: the C ABI carries no untagged-page text (A1193). Y04: per-turn work on every untagged page, with no turn gate run. Y07: L07's CMap row is still `stop`. Y08: the document memo is scanned linearly at every `Do`. Y12: the qualified-level reason is one bool. Y15: three doc comments still say every restriction is off by default. Y17: a merge source with no fields left still sets `/NeedAppearances`. Y18: `plan_unsigned` lost its doc line. Y20: the whole-file writer takes a `/Crypt` stage at any position. Y21: the `/V`–`/R` pairing ignores `/P`. |

## Owner answers built short of their Owes line

A1156 (Y13), A1171 (Y10), A1176 (Y06) and A1177 (Y05). Y10 and part of Y05 were disclosed as
"left" in the round's record. The Owes line is the owner's, so they are filed all the same. Y13
needs a decision: ADR 4007's Cost paragraph reads Table 227's press as outside the restriction
for widget actions. **Q1376** asks whether `ask` and `warn` also cover a press on a read-only
annotation.

## Fix groups, in order

1. **G1-every-act-meets-its-level**: Y19, Y13 (after Q1376), Y14, Y01, Y15.
2. **G2-a-signature-is-judged-as-signed**: Y11, Y09, Y02, Y10, Y12.
3. **G3-every-loss-stated**: Y05, Y06, Y07.
4. **G4-a-piece-carries-only-its-fields**: Y16, Y17, Y18.
5. **G5-the-encrypted-writer**: Y20, Y21.
6. **G6-untagged-text-and-the-turn**: Y04 and Y08 (measure `turn_path` first), then Y03.

## Not read

The rounds of the first half (2387's brief). The ledger rows each round cited, beyond the
quotations its ADRs make. No round's tests were run, because the brief forbids `cargo`. A claim
here that a test passes vacuously, or fails, is therefore a reading.
