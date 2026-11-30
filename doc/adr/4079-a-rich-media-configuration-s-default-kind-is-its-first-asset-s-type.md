# 4079 — A rich media configuration's default kind is its first asset's type

Session 2411. Status: **accepted and built**. Code: `pdf-model`'s `media/rich_media.rs`
(`instances`, `asset_scene`). Clause: ISO 32000-2 §13.7.2.3.3, Tables 342 and 343. Review 2391
finding Y16; builds on ADR 3867.

## Context

Table 342's `/Subtype` is optional, and its default is stated:

> If no value is specified, the run time shall determines the scene type by referring to the type
> of asset file specified by the first element in the Instances array.

`instances` took the first instance's own Table 343 `/Subtype` name instead, so a configuration and
first instance that both state none were refused though the asset's type decides the kind, and an
element of `/Instances` that is not a dictionary was dropped without a word.

## Decision

1. **The first element's asset decides.** Where the configuration states no `/Subtype`, the kind is
   the scene its first element's asset is of (`asset_scene`): the type `asset_type` reads — Table 44's
   `/Subtype`, else the name's extension (ADR 3867) — with `video/`, `audio/` and `model/` naming
   `Video`, `Sound` and `3D`. An `.mp4` name with no stated type names neither, since sound or video
   may fill it; that ambiguity is read as "no scene".
2. **The instance's own `/Subtype` is the stated repair** only where the asset's type names no scene,
   and the note says so. Neither naming one refuses the configuration by name, as does a first element
   that is not a dictionary — the element the table refers to is not an instance.
3. **An instance stating no `/Subtype`** — Table 343 makes it "Required" — is of its asset's scene,
   said; an element that is not a dictionary is counted and said as passed over.

## Consequences

13.7.2.3.3 is `implemented` (`rich_media.rs::a_configuration_stating_no_kind_takes_its_first_assets_type`,
seen failing on the old reading).
