Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: pin `hayro-jpeg2000` in `Cargo.toml`/`Cargo.lock` to `close2/hayro` branch `quorra/t88-patches` commit `5184ea7b9c9bf5812251179526ccbe9f6286be0e` and build stage 3 (clearing 38-bit redacted components to `1` instead of `0`, reported in the removal report, while continuing to refuse non-redacted `0` samples by name); track upstream offer at https://github.com/LaurenzV/hayro/issues/1970 (rebased PR if upstream expresses interest)

> q2246: 1) please apply and offer it upstream and include both Infos in the answer
> 2) option 1

Reading:
1. **Patch applied & offered upstream (Option 1):** Applied `doc/patches/hayro-jpeg2000-exact-reversible-decode.patch` onto `close2/hayro` branch `quorra/t88-patches` as commit `5184ea7b9c9bf5812251179526ccbe9f6286be0e` (`https://github.com/close2/hayro/commit/5184ea7b9c9bf5812251179526ccbe9f6286be0e`; `cargo test -p hayro-jpeg2000 --lib`: 10/10 passed). Because `LaurenzV/hayro` `main` has diverged since `ea9c81dc`, offered the patch upstream via https://github.com/LaurenzV/hayro/issues/1970 (ready to rebase onto `main` as a PR if upstream wants it).
2. **38-bit clearing value (Option 1):** Clear a 38-bit redacted component to `1` (`2^-38` of the range away, leaking nothing of the destroyed content, noted in the removal report), while samples outside the redacted region that are `0` still refuse the page by name.
