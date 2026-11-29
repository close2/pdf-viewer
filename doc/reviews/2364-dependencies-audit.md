# 2364 — The dependencies audited: what reads a document's bytes, where, and under what terms

A read-only review of main at `e686f9c17`, worked in the worktree `pdf-viewer-audit4`. Nothing was
built and no `cargo` command ran. The question was the one a supply-chain reviewer puts to principle
3. Which dependencies with `unsafe` decode a document's bytes, and in which process? Which C or C++
code is linked, and where? It also asked what the duplicate versions cost, whether the forks are the
owner's and are what they say, how the licences sit against Apache-2.0, which packages are
unmaintained, yanked or behind, whether any build script fetches or runs code, and whether a build
gives a crate more features than its manifest asks for. The evidence came from the manifests,
`Cargo.lock` and `fuzz/Cargo.lock`, and the sources of the locked versions. It also used the
crates.io index and tarballs, the RustSec advisory database at its commit of 2026-11-28, and two
upstream release notes. A fetched fact is evidence about a dependency and is cited as such.

The findings are in `2364-dependencies-audit/findings.json`: 15 findings, 2 high, 7 medium and 6
low. Reviews 2307 to 2346 were checked for overlap. Three findings there are not filed again:
2307-S01 (the default windows parse in the unconfined process), 2307-S10 with Q1129/A1129 (zlib-rs
and zune-jpeg decode document bytes with their own `unsafe`; A1129's work is owed and not built),
and 2312-A06 (`memmap2` in `inherited-descriptors`). No owner question was needed.

## Where the `unsafe` that reads a document runs

Counts are lines with `\bunsafe\b` outside comment lines in each locked version's `src/`. Crates
that forbid `unsafe` in their own source are named so that the table is complete.

| process | dependency (lines) | what it is handed |
|---|---|---|
| host, every window | `zlib-rs` 0.6.6 (450) under `flate2` (36) | every `FlateDecode` stream (Q1129, A1129 owed; D01) |
| host, every window | `zune-jpeg`, the owner's fork (79) | every `DCTDecode` image (Q1129, A1129 owed) |
| host, every window | `aes` (146), `sha2` (53), `sha1` (7), `md-5` (1) | §7.6's decryption and its key derivation (ADR 0031) |
| host, every window | `tiny-skia` (151, SIMD lanes) | every processor frame's paths and images (D03) |
| host, every window | `font-types` (3) under `read-fonts` and `skrifa` (none) | every embedded font program |
| host, every window | `unicode-normalization` (5), `unicode-bidi` (1), ICU4X (`zerovec` 235) | document text (doc/stack.md) |
| host, every window | RustCrypto curves, `crypto-bigint` (14), `curve25519-dalek` (33) | a document's signatures (doc/stack.md) |
| `pdf-sandbox-worker` | `hayro-jbig2`, `hayro-jpeg2000` (forbid); `mozjpeg-rs` (forbid) over `safe_arch` (1157), `safe_unaligned_simd` (607), `wide` (443), `archmage` (107) | JBIG2, JPEG 2000, and samples to encode |
| `pdf-script-worker` | `boa_engine` (277), `boa_gc` (175) | a document's scripts (ADR 1590) |
| `pdf-media-worker` | `rusty_aac` (3 in the scalar build), `rusty_h264-decoder` (forbid) over `wide` 0.7 and `safe_arch` 0.7 | a clip's AAC and H.264 (ADRs 3382, 3526) |

`--no-sandbox` and the three confined programs that set `Isolation::InProcess` move the first
worker's row into their own process, by design.

**C and C++, and where each is linked.** `ring` (90 C and assembly files) goes into every window and
the C ABI library through `viewer-host`, under the named exception. GTK 4, Pango, Cairo, GLib and
graphene are in `quorra-gtk`. Qt 6 is in `quorra-qt` through `cxx`, with about 4 900 lines of this
tree's own C++ (D09). ALSA is in `quorra-sound` alone, behind `device`. The Vulkan or GL driver is
loaded at run time by wgpu in every window. libFuzzer is linked only into the fuzz targets. No
confined worker links any C. `fuser` is pure Rust on Linux.

## Findings

- **D01 (high).** zlib-rs 0.6.6 has undefined behaviour when its `Inflate` is dropped, and flate2
  wraps that exact type. Every Flate stream inflated in the host creates and drops one. zlib-rs
  0.6.9 fixes it in upstream PR 555. No advisory names the fix, so `cargo deny` cannot see it.
- **D02 (medium).** Nothing measures how far the document path's dependencies lag their patch
  releases: zlib-rs, flate2, aes, landlock, memmap2.
- **D03 (medium).** The sweep A1129 owes covers `pdf-syntax` and `pdf-model` only. Outside it,
  tiny-skia's SIMD `unsafe` draws every processor frame in the host, and `pdf-font` and
  `pdf-signature` bring their own `unsafe`-bearing packages.
- **D04 (medium).** The script worker and the sound helper are built with no `-p`, so they are
  compiled with every feature the windows ask for. This is the unification ADR 1714 keeps out of a
  worker, and ADR 1616's own line has `-p`.
- **D05 (medium).** The CI snapshot ships no script worker, media worker or sound helper, while
  `ci.yml` says the sound helper ships on every target.
- **D06 (high).** The published binaries carry LICENSE and NOTICE and none of the third-party
  notices that BSD condition 2 and MIT require of a binary distribution. Among those owed are
  tiny-skia's, mozjpeg-rs's (with its Independent JPEG Group sentence) and the dalek crates'.
- **D07 (medium).** The Windows zip redistributes the Windows App SDK runtime from a NuGet graph
  with no lock file, no licence check and no section in NOTICE.
- **D08 (medium).** The jobs that build the released binaries run third-party actions by mutable
  tag. Only the artifact hand-off is pinned to a commit, and `ci.yml` declares no token
  permissions.
- **D09 (medium).** The Qt host's C++ builds a `QImage` from a width and height that nothing
  checks against the buffer's length. `Image::is_consistent`'s doc names that boundary, and the
  GTK path checks it.
- **D10 (low).** `deny.toml` bans OpenSSL by name but not C zlib or the C codecs. One `flate2/zlib`
  feature would move every document inflate to C, because flate2 prefers a C backend.
- **D11 (low).** tiny-skia's default `png-format` brings png into every window. png's default
  flate2 then turns `rust_backend` on in the flate2 the documents use.
- **D12 (low).** Every window links the media worker's AAC and H.264 decoders, because that crate
  has no feature fence of the kind `engine` and `device` provide.
- **D13 (low).** vello 0.9 keeps a second wgpu stack and a second skrifa in every workspace build.
  vello 0.11 takes wgpu 30. The shipped duplicates are listed in the finding.
- **D14 (low).** Upstream hayro-jbig2 0.4.0 adds the extended template, which is ADR 2102's
  subject, so the fork's retirement condition may be met. The forks themselves match what
  deny.toml says of them.
- **D15 (low).** doc/stack.md names `ashpd`, which is not in the lock, and calls the H.264 decoder
  "Not used" although it is linked.

## What holds

- **Licences.** Every package in `Cargo.lock` has a licence expression `deny.toml`'s allow list
  satisfies, with the two BSL-1.0 exceptions it names. None is incompatible with Apache-2.0. The
  three git crates take their licence from the fork's workspace (`Apache-2.0 OR MIT`).
- **Forks.** Both git sources are `close2`, the owner's account, and are pinned by `rev` in the
  manifest and the lock. At `7e39af4`, `hayro-jpeg2000` and `hayro-ccitt` are byte for byte
  crates.io 0.4.1 and 0.4.0, and `hayro-jbig2` differs from 0.3.1 in five files. At `1c7d01b`,
  `zune-jpeg` differs from crates.io 0.5.15 in `bitstream.rs` and `mcu.rs` alone, and `zune-core`
  not at all.
- **Advisories and yanks.** The RustSec match of both lockfiles finds only the six advisories
  `deny.toml` ignores, each with its argument. None of the 666 registry versions is yanked in the
  index this review read. `fuzz/Cargo.lock` names no version or source that the root lock does not
  have.
- **Build scripts.** None fetches anything. The `Command::new` calls are `rustc --version` probes,
  `ring`'s NASM on Windows, and `cxx-qt-build`'s `qmake`. The workspace's five build scripts read
  files in the tree.
- **The sandbox worker's features.** `worker_features.rs` holds the separate build and the
  resolution it makes, for `pdf-sandbox` (ADR 1714). The encoder's own SIMD sits in that worker
  only.
- **ring.** It reaches `viewer-host` and the crates above it. No confined program links it.

## Fix groups, in order

1. **G1 the lockfile's document path is current** (D01, D02): `cargo update -p zlib-rs -p
   flate2`, with D01's Miri test first. Then the lag census.
2. **G6 host boundaries** (D09): `is_consistent` asked before the bridge, with its test.
3. **G4 release packaging and notices** (D06, D05, D07): a generated third-party notices file
   shipped beside NOTICE and printed by `--licences`, then the three helpers in the snapshot, then
   the NuGet lock and its notice.
4. **G3 worker builds** (D04, D12): `-p` in `install_featured`, `worker_features.rs` widened to
   the script and media workers, and the media decoders behind a feature.
5. **G5 CI supply chain** (D08): every `uses:` pinned to a commit, and token permissions declared.
6. **G2 unsafe accounting (A1129)** (D03, D15): A1129's option-1 sweep, widened to what a window
   links, with doc/stack.md held to the lock.
7. **G7 deny policy and feature hygiene** (D10, D11): the C backends banned and calibrated by
   planting, and tiny-skia's features narrowed.
8. **G9 forks** (D14) and **G8 duplicates** (D13): measurements first.

## Read and not read

Read: `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.toml` and `fuzz/Cargo.lock`, `deny.toml`, every
member manifest, `doc/stack.md`, ADRs 0014, 0031, 1616, 1625, 2102 and 3526 where they touch
dependencies, Q1129 and A1129, A227 and A979, `NOTICE`'s preamble, `tools/batch.sh`'s install,
`ci.yml`'s deny and snapshot jobs, `snapshot.yml`, `worker_features.rs`'s header and tests, the Qt
host's two `QImage` sites and their Rust producers, and `pdf-sandbox`'s isolation switch. From the
dependencies: the `unsafe` lines, build scripts, `links` keys and licence fields of every locked
version. From upstream: the hayro-jbig2 0.4.0 changelog, and the zlib-rs and flate2 release notes.

Not read: the `unsafe` blocks themselves beyond tiny-skia's and the media crates' (the counts say
where, not whether each is sound). Not read either: the Windows App SDK's licence text (D07 leaves
it to its fix round), the macOS and Windows target graphs beyond the lockfile, the KIO plugin's
CMake graph, and the GPU drivers.
