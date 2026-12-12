# 2811 — Links and remote documents in every window's menu

2026-12-12, `pdf-viewer-lane6`, branch `round-2811` (977595007). The audit lane: review 2315's E14
family under A2296, review 2316's R05, review 2317's C07 and C08, and `quorra-print`'s level.

- **2315-E14** (ADR 6694, A2296), **landed**: round 2795's kept patch (`PathError`, `EventError`,
  `FormError` for `Step::path`, `Form::resolve`, `Form::set`, `FormAnswers`), its variant tests failing
  first then; split here into three tests for clippy. `Ran::outcome` stays a sentence (A2296's shape);
  the two wires carry the sentence, the window's form answers `FormError::Unasked`; `pdf-script`'s `som`
  keeps its sentence. Owner audit file adapted: `crates/viewer-core/tests/document_trigger_timing_residual_audit.rs`,
  `.map_err(|error| error.to_string())` at four runner calls, nothing else.
- **2316-R05** (ADR 6693), **premise held**: `Act::OpeningLinks`, `Act::OpeningRemote` and their
  `ActLevel`s in `Restrictions`, `ask` by default; `WindowState`'s two fields gone, `requests::link` and
  `remote` read the menu's level; `quorra`, `quorra-confined`'s card and GTK follow; the C ABI's rows are
  read by index, so no number is added. Failing first: both tests did not compile (viewer-host's
  `links_and_remote_documents_are_acts_with_their_four_levels`, viewer-ffi's `refuse_picked_in_the_menu_…`).
- **2317-C08** (ADR 6695), **premise held**: `Preparing::start` a `Builder` spawn on `BESIDE_STACK`, a
  refusal said as `Event::Reported`, one preparation at a time; `message_budget` subtracts the drawer,
  preparation and read-ahead stacks. Failing first: under a lowered `RLIMIT_AS` in a child, "failed to
  spawn thread". `viewer_core::Preparation::document` added.
- **2317-C07** (ADR 6696), **premise held, change declined**: a slot reserved before each decode would
  cap a page's in-process JPEG decodes at two and refuse the third; `MAX_ABANDONED` now states its bound.
- **`quorra-print`**: ADR 4337 names no operation whose level answers a loss; Q2312 filed, nothing built.
- Teaching: form 2, 4, 6, page 7, signature 5, copy 5 re-read whole; none described what changed; stamped.

Ledger: no row moved (§12.6.4.3, §12.6.4.8 `implemented`). `expected-failures-current.json` unchanged.

**Gates.** `final.sh` (`-p pdf-model pdf-formcalc pdf-script pdf-script-worker pdf-sandbox viewer-core
viewer-host viewer-confined viewer-ffi viewer-ui viewer-gtk viewer-qt viewer-accessibility viewer-device
print-windows`, with `audit-diff`, `pdf-model`'s three gates-profile tests and `fuzz`), run twice. Run 1,
stopped after audit-diff: windows 101 (the C08 test's `rustix::process`, now Linux-only), nextest 100 on
`chrome::tests::the_menus_keyboard_lands_only_on_levels` (it lists the acts). Run 2, final source, stamps
equal: fmt, clippy, bins, windows 0; nextest 100, 6266 of 6267, the one a wall-clock comb test at load
150 that passed in run 1 and alone after; audit-diff, doc, `corpus`, `raster_golden`, `drawn_while_read`,
fuzz 0; conf 100 on this placeholder alone, then rerun whole: 0.

**Left, in order.** (1) Q2312's answer, then `quorra-print`'s list. (2) C07: an owner question (no
number was allotted) on an exact bound against refusing ordinary images. (3) C08's rest: a flag
`Preparation::run` checks, to stop a superseded preparation. (4) E14's rest: `FormError` typed across
the confined and script-worker wires. (5) Q2302's answer, then ADR 6614's switches.
