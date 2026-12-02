# 2474 — The gates, tools and smaller crates audited since the last audits

This is a read-only audit of main at `486197438`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The question is what changed since `a9e3fe024` in `tools/`, `crates/pdf-colour`,
`crates/pdf-archive`, `crates/pdf-fuse`, `fuzz/` and `hosts/windows`, outside fixtures: about
2,650 added lines over 39 files. The main subjects are:

- the bands retake taking the measuring machine's own rows (ADR 4255, `tools/bands.sh template`,
  `tests/bands.rs`);
- the gate against corpus walks on `rayon`'s pool (ADRs 4251, 4252, `tests/parallel_walks.rs`);
- the lockfile sweep of the `unsafe` the document process links (ADR 4260, ADR 4283,
  `tests/unsafe_dependencies.rs`);
- `xfa-form`'s boundary and its entry into the repair census (ADR 4277);
- the drive's software Vulkan pin (ADR 4049, `tests/drive_pins.rs`);
- the rich media rows' ledger check, and the wrapper-seconds check loosened;
- the revocation and `vfs_write` fuzz targets;
- the sRGB grey profile (ADR 4066);
- the survey's walks keyed by colour spaces, and its leading revisits (ADR 4111, 2391-Y19);
- the FUSE face's copy onto a page (ADR 4232);
- the Windows host's preferences and fresh copy dialogues.

I read each changed gate as a round that must trust it would. Does it check what its name says?
Could it pass while the thing it guards is broken? Does a recalibration keep a regression red?

To avoid filing anything twice, I checked the findings of reviews 2307 to 2398 and 2466 to 2473
that name these paths. These candidates were already filed and are left out:

- 2364-D03: the `unsafe` sweep's scope is `pdf-syntax` and `pdf-model` only.
- 2346-Q06: the band rule spans two modes.
- 2346-Q07: clock gates run at nice 19.
- 2315-E02: `pdf-colour` is outside the repair census.
- 2472-T02: an open for writing of a listed page replaces it, `O_APPEND` included.
- 2396-I01 to I07: the Windows host.

## Findings

Nine findings: 0 high, 3 medium, 6 low. Each is in `findings.json`, with the failing test a fix
round writes first.

| id | severity | what |
|---|---|---|
| G01 | medium | A retake drops the hand-taken clock-level split (`_lowest_ms`, `_raised_mhz`) from the machine's own file, against ADR 4255's stated consequence |
| G02 | medium | A retake re-bands a regression silently: the old band is in hand and never compared |
| G03 | medium | The survey's leading revisit is N x M: `reached` grows per invocation and is re-walked on every later revisit |
| G04 | low | `parallel_walks.rs` does not read a library's `src/` or `test-support/`, and a raw string can hide calls |
| G05 | low | The repair census's `Noted::` recorder matches an unrelated geospatial type in `pdf-model` |
| G06 | low | The drive's pin is environment only: no window reports its adapter, and two un-pin spellings pass |
| G07 | low | The Windows interop's new revocation and settings imports have no caller; 2396-I01 still stands |
| G08 | low | The `unsafe` sweep skips a renamed dependency (latent) |
| G09 | low | The revocation fuzz target exempts every indirect miss, including RFC 5280 section 5.3.3's default entries |

### The bands tools (G01, G02)

The question was whether the retake on the machine's own directory keeps a regression red. ADR
4255 fixed a real loss: a retake on the RX 580 under Vulkan would have written the software
adapter's `none` over two bands. `tests/bands.rs` holds the choice of directory, and that test is
sound.

Two holes remain. First, `bands.py`'s `render` skips the clock-level split by design ("taken by
hand, not here"). Now that the template is the machine's own file, a retake on the RX 580 under
OpenGL deletes the two `step_lowest_ms` splits that file states, and still exits 0.

Second, nothing in the retake compares the new band with the old one. The old band is in the
template it reads, so the instrument whose job is recalibration cannot tell a recalibration from
absorbing a regression.

### The sweeps (G04, G05, G08)

`parallel_walks.rs`, `unsafe_dependencies.rs` and `xfa_form_boundary.rs` each derive their
population, and each shows a plant before its answer is believed. Their holes are latent: no walk,
site or dependency escapes today. Each is a scope by place that a move would escape, which is
2460's trap. For `parallel_walks.rs`, that means a helper in a library's `src/`, or the shared
`test-support/` directory. For the repair census, it means a substring recorder that holds for
crates it was not added for. For the `unsafe` sweep, it means a dependency key that is an alias.

`xfa_form_boundary.rs` reads the full normal graph, so a `pdf-*` crate reached through any
workspace crate is caught. `ledger_notes.rs`'s rich media check is a phrase ratchet and does what
it says. `batch.rs` dropped the wrapper-seconds upper bound, and its comment states why.

### The survey (G03)

The colour-space key that ADR 4111 added to `visited` is bounded: each walk still spends from
`TOKEN_BUDGET`, and records stop at `MAX_STREAMS`. The leading revisit is not bounded. Once a
record's leading is `None`, every revisit under a stated leading runs `unsettle_reached` again
over a list that has grown by one entry per invocation. The cost is the product of two counts
that the token budget allows to reach millions each.

### The fuzz targets and seeds

`vfs_write` reaches the sixth verb, and its seed script frames it. The replacement property is
asserted, a single commit and the page count, and only where the run is a `ReplacePage`. The
revocation target reaches `published_certificates`, `crl_signers` and `entry_named`. Its new
exemption is the one weakened property (G09). The nested-content seed's comment was brought up to
date with ADR 4075. CI still builds every target and runs three of them; 2366-Z07 covers that job's
`continue-on-error`.

### `pdf-colour`, `pdf-fuse`, `hosts/windows`

The grey profile is a v2.2 `mntr`/`GRAY` profile with ICC.1's four required tags. It is
checked-in bytes, and a test holds them to the generator. Its round trip is tested through this
crate's engine, so that test is evidence about the engine and the profile together. It is cited
to ISO 19005-2 section 6.2.4.3, §8.6.5.6 and §10.4.2.2, and nothing is computed at launch.

`pdf-fuse`'s change maps one more errno and routes an open for writing through
`create_replacing`, which 2472-T02 already examined.

The Windows constants all agree with `quorra.h`. The two new owed kinds are read with their text.
A Windows round should start from 2396-I01, which still stands, rather than from G07.

## Not read

- The `HELD` reasons of `parallel_walks.rs`: I checked whether any census example runs under a
  gate (none does), but did not verify that each walk's work waits on nothing in `rayon`.
- `stack.md`'s table rows, one by one.
- `doc/checks/` band values.
- `tools/drive-windows.sh` beyond its pin and launches.
- `pdf-archive`'s soft-mask blending change, beyond its condition.
- The `fuzz/Cargo.lock` delta.
