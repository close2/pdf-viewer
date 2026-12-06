# 2561 — A date is restated with its colon, and a mount states its host's language

2026-12-06, worked in the worktree `pdf-viewer-lane3`, on main at `7d5c0659f`. Records 2546 and
2547's left items, under the owner's "elegant remedy first, else a stated loss" (`doc/todo/81`).

- ADR 4717: a metadata date whose difference from UTC alone is basic beside an extended date and
  time (`2025-01-15T02:23:57+0100`, eleven PDF/UA samples) names one instant, so the archive writes
  it `+01:00` (`iso_8601::zone_in_the_expressions_format`, `xmp::restate_simple_value`,
  `Rewrite::DateZoneInOneFormat`); the report lists every restated property with the producer's
  value (`restated_metadata_properties`). A basic date or time beside extended ones keeps the loss.
  Fixture `a_date_whose_zone_alone_is_basic_is_restated_and_nothing_is_lost`; veraPDF passes its
  output at 2b.
- ADR 4718: a census of the 138 PDF 2.0 samples found no construct PDF 2.0 added but the header,
  the catalog's `/Version` and the structure namespaces (136), with `Math` and `Q` unmapped in two
  each. Decided per construct: the header and `/Version` are ADR 3748's restatement, the
  namespaces a restatement where TS 32005's common types or the file's own `/RoleMapNS` carry
  every element, an unreachable type a named loss at 2b and 2u and a refusal at 2a. Nothing is
  built: it rests on a survey saying nothing else in the file is PDF 2.0's, which is first.
- ADR 4719: `pdf_vfs::Config::language`, carried by `Query::SetInformation` to
  `Edit::SetInformationIn`; `quorrafs --lang`. Fixture
  `a_title_written_through_the_mount_is_stated_in_the_hosts_language_and_only_there`.

**The walk** (`state.sh writer`'s PDF/UA gate, before → after): archive 2a refused 101 → 90, 2b
97 → 86, 2u 97 → 86, 4 46 → 46; every operation (c) 0, and the other five writer walks clean.
`metadata/properties-use-known-schemas` left the refusal list at every part-2 level.

**Left, in order.** (1) ADR 4718's survey, then its steps 1 to 3 (51 refusals at each PDF/A-2
level). (2) The viewer's save states the host's language (ADR 4719's left): `pdf_model::pdfua` and
`viewer-core`'s editing were other rounds' this batch. (3) Record 2547's remaining classes.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-archive, pdf-model, pdf-transform,
pdf-vfs and pdf-fuse 0; `platform-check --lint x86_64-pc-windows-gnu` 0; the four worker bins 0;
nextest `--lib --bins --tests -j 8` of those and viewer-core, pdf-vfs-ffi and viewer-host under
`xvfb-run -a` 0, 6879 passed, the manifest expecting none; rustdoc of the five 0; `fuzz` 0;
conformance 0 after `git add -N`, its first runs failing on this round's scratch scripts (staged
by a bare `git add -N .`), a path outside the tree in ADR 4718, and two unmarked slice defaults.
