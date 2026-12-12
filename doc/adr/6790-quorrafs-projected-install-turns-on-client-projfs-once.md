# 6790 — `quorrafs-projected --install` turns on `Client-ProjFS` once

Session 2823. Status: **accepted and built** (`crates/pdf-projfs/src/install.rs`,
`windows_sandbox::token_is_elevated`, the Windows snapshot's `quorrafs-projected` and
`pdf-vfs-worker`, CI's ProjFS step). A2160; ADRs 2374, 5197, 5477, 5527; `doc/todo/35` item 2.

## Context

The Windows face stands on the Projected File System, Windows' optional feature `Client-ProjFS`,
off by default (ADR 5477). The owner's answer A2160 ships the face on it, the one-time step of
turning it on named by the installer and the first run. This project installs nothing on Windows:
it ships an unpacked folder in a zip (ADR 2374), and its one precedent for a one-time step is
`quorra-print --install` (ADR 5197). The snapshot did not ship `quorrafs-projected` at all, and
its matrix said `pdf-vfs` does not compile on Windows, which ADR 5477's bytes over the pipe ended.

## Decision

1. **The step is the program's own**: `quorrafs-projected --install` runs Windows' `dism.exe`
   from `%SystemRoot%\System32`, never from `PATH`, with `/Online /English /Enable-Feature
   /FeatureName:Client-ProjFS /NoRestart`: the command an administrator would type, with no
   `unsafe` function, messages in English so a refusal reads alike on every system, and no
   restart Windows takes by itself.
2. **Three questions, each asked only where the last leaves it open.** A Windows whose library
   loads (`windows_projection::available`, the projection's own first question) is told the
   feature is on already, and nothing else is asked: idempotent, and no administrator needed to
   hear it. Otherwise a process without an administrator's full token (`TokenElevation`, read by
   `windows_sandbox::token_is_elevated` beside the other token read-backs) is refused by name with
   both ways to take the step, before Windows is asked; `dism.exe`'s own refusal, its status 740,
   is a line in the system's language. Otherwise `dism.exe` decides.
3. **Statuses**, in `quorra-print --install`'s numbering where they mean the same: 0 on and
   usable now, 4 on at the next restart (`dism.exe`'s 3010, or a success after which the library
   still does not load), 3 not an administrator (and `dism.exe`'s 740), 7 refused with
   `dism.exe`'s words, 2 on another system.
4. **The first run names it**: a projection refused for a missing Projected File System says
   `windows-projection`'s sentence — the feature and Windows' PowerShell line — and the program
   adds its own step. `windows-projection` keeps knowing nothing of its one caller.
5. **The snapshot ships it**: `quorrafs-projected` and `pdf-vfs-worker` in the Windows archive,
   a MANIFEST line, and a README paragraph that says the step. CI's Windows job takes the step
   with `cargo run ... -- --install`, so the step CI takes and the step a person takes are one,
   and still reads the feature's state back with PowerShell before the projection's tests.
6. **The start's "not done" sentence goes**: every write of RFC 0003 section 5.2 reaches the
   document since ADR 6781, and a rename or a link is refused by section 5.3 with its own sentence.

## Cost

- The path from off to on is tested by its decisions on every platform and on the notebook only
  where the feature is on and the session elevated; the notebook is not left with the feature
  off to run it, so `dism.exe`'s 0 and 3010 have been read from Microsoft's documentation, not
  seen.
- "On" is read as the library loading, as the projection reads it; a Windows where the library
  loads and the driver does not is refused when the projection starts, with Windows' words.
