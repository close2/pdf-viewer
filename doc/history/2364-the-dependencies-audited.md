# 2364 — The dependencies, audited

A read-only round on main at `e686f9c17` that built nothing, worked in the worktree
`pdf-viewer-audit4`. It audited the dependency graph against principle 3 and as supply chain.
It asked which `unsafe` reads a document's bytes and in which process, which C and C++ is linked
and where, what the duplicates cost, whether the forks are what they say, how the licences sit,
and what is unmaintained, yanked or behind. It also checked the build scripts and feature
unification. The review is `doc/reviews/2364-dependencies-audit.md`, and its findings are in
`doc/reviews/2364-dependencies-audit/findings.json`: 15 findings, 2 high, 7 medium and 6 low.

- **D01.** zlib-rs 0.6.6 has undefined behaviour when its `Inflate` is dropped. flate2 wraps that
  type for every Flate stream in the host, and 0.6.9 fixes it, with no advisory naming the fix.
- **D06.** The released binaries carry none of the BSD or MIT notices of the crates they link.
- **D02 to D05, D07 to D09.** These cover patch-release lag, the scope of A1129's sweep, the
  script worker built with every member's features, three helpers missing from the snapshot, an
  unlocked NuGet graph, actions pinned by tag, and an unchecked `QImage` in the Qt host.
- **D10 to D15.** These cover the C backends deny.toml does not ban, tiny-skia's default
  features, the media decoders linked into every window, a second wgpu stack, a fork upstream may
  have caught up with, and doc/stack.md against the lock.

What was checked and holds: every licence satisfies deny.toml's policy, the forks are the owner's
and match their stated diffs, no locked version is yanked, the RustSec match finds only the six
ignored advisories, and no build script fetches anything. Reviews 2307 to 2346 were checked for
overlap. 2307-S01, 2307-S10 (with A1129) and 2312-A06 are not filed again. No owner question was
needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
