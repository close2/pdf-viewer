# 2548 — C prints on Windows, a silent job prints one copy, and native colour is decided per space

2026-12-05, worktree `pdf-viewer-lane6` on main at `f32dff13c`. Records 2538 and 2544's left; A1835.

- **The C program's Windows half (ADR 4617).** `c/print_a_job.c` takes an optional printer: given
  one, its queued job is spooled there and waited for (`_set_wait(120)`); without one it is Linux's
  status 7 as before. `ci.yml`'s `print-windows` job builds `viewer_ffi.dll`, compiles the program
  with the runner's `clang` under the Linux test's flags, runs it against a "Microsoft Print To PDF"
  queue on a file port, requires the lines the Linux test requires plus `queued: exit 0` and the
  `/NumCopies` line, and reads the print back with `printed_check vector-page.pdf <print> 1`. It
  compiles here with `gcc` and `x86_64-w64-mingw32-gcc` under `-Wall -Wextra -Werror`. **Not run on
  Windows**: this session's permission check refused the `ci/round-2548-1` probe push.
- **The copy count.** Neither side was wrong on main. Record 2538's two-page print (run 47495040061,
  job 145596127778) reported `copies: 2 (Table 147)`: its tree, based on `03dbbdaa8`, did not yet
  hold ADR 4546 (`4cdab2f58`, round 2537, is not its ancestor), so ADR 4526's silent plan still took
  `/NumCopies`. Main's run 47523731688 (job 145685476480, green) says "the document's /NumCopies
  asks for 2 ... (ADR 4546)", `copies: the queue's DEVMODE`, and `pages: 1 (expected 1: 1 copies of
  1)` for `vector-page`; `printed_check`'s default of one copy stands.
- **Native colour (ADRs 4618 to 4624), decided, not built.** ECMA-388 (first edition) clause 15 read
  from Ecma's PDF: `ContextColor` under a profile part with a Required Resource relationship
  [M2.10], [M8.12], [M8.44], [M8.52], [M8.58]. 4618: a print interpretation's side table of
  source values and profile bytes, used only for opaque `Normal` solid marks under
  `RelativeColorimetric` with no transfer function, overprint or blending space, the profile's class,
  channels and version (2.x or 4.0) checked. 4619 `ICCBased`: the document's own profile. 4620
  `DeviceGray`/`DeviceRGB`: sRGB. 4621 `DeviceCMYK`: the output intent's `/DestOutputProfile`, else
  sRGB. 4622 `Separation`/`DeviceN`: the alternate, except a process-only CMYK `DeviceN`. 4623
  CIE-based: sRGB; `Indexed`: its base's route. 4624 gradients and images: sRGB.
  Not built: the side table crosses `pdf-model`, `pdf-render`, `viewer-confined` and `viewer-core`.
- **Ledger**: no row moves (RFC 0017's ABI and ECMA-388 are not ledgered).

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`print-job`, `print-windows`, `viewer-ffi`,
`viewer-core`, `viewer-confined`) 0; `platform-check.sh --lint x86_64-pc-windows-gnu` 0; clippy
`print-windows` msvc 0; `pdf-sandbox --bins` 0; nextest `-j 8 --lib --bins --tests` of the set 1 125
passed, 6 failed, 3 skipped — record 2544's six window tests, workers unbuilt; with both built, 7 of 7 pass;
`cargo test -p conformance` 0. No manifest difference; rustdoc and `fuzz` not owed (no Rust changed).

**Left**, in order: the C step's first Windows run; ADR 4619's build, failing tests first (the side
table, the confined protocol, `PrintPage`, `ContextColor` and profile parts in `print-job`'s writer
and reader with `pdf-colour` behind check 3, `--native-colour` and its C setter); ADR 4621's route.
