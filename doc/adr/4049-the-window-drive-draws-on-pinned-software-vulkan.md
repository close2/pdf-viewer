# 4049 — The window drive draws on pinned software Vulkan

Session 2402. Status: **accepted**. Context: review 2394 finding U05; ADRs 2663 (both halves of
the pin), 2664 (the clock gates' lock) and 2675 (a device's allocations are device work).

**U05.** `tools/drive-windows.sh` started `quorra`, `quorra-confined`, `quorra-gtk` and `quorra-qt`
unpinned and unlocked. On this VM wgpu picks the shared RX 580 when nothing is pinned, and a
window holds the device it brought up for its whole life. The shipped binaries install no lock
hook, so nothing took `/run/lock/gpu.lock` for them.

**Decision.** The drive exports `WGPU_BACKEND=vulkan` and `VK_ICD_FILENAMES` naming lavapipe's
driver file once, before the first window, and refuses to start where that file is missing. A
missing file would leave Vulkan with no driver, and wgpu would then draw on the card through
OpenGL without a word.

**Why the pin and not the lock.** A window holds its device from start to close, a drive step
lasts seconds to minutes, and there are many steps. Locking each window would hold the shared
lock for every step's whole life, which is the long hold the owner asked to end (CLAUDE.md, the
machine). The drive judges what the windows do (titles, keys, positions, photographs), not how
fast the card draws, so software Vulkan loses it nothing it measures. `doc/environment.md`
already describes the drive as running on lavapipe. `tools/zoom-probe-drive.py --headless` has
the same shape and is not changed here.

**Evidence.** `tools/conformance/tests/drive_pins.rs` reads the script and requires one line that
exports both halves, naming `lvp_icd.json`, before the first `"$BIN/$WINDOW"` launch, and no line
after it that unsets either half or names the hardware driver file.
