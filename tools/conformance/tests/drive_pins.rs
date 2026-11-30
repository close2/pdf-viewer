//! `tools/drive-windows.sh` draws every window on software Vulkan, pinned by both halves.
//!
//! The drive starts the shipped windows, which install no lock hook (ADR 2664), and each holds
//! the device it brought up for its whole life. Unpinned, wgpu picks the shared RX 580, and
//! another process's allocation during that life corrupts a job and can reset the card (ADR
//! 2675). So the drive pins lavapipe, and ADR 2663 is why the pin has two halves: a driver file
//! named with no `WGPU_BACKEND=vulkan`, or a backend named with no driver file, leaves wgpu on
//! OpenGL on the hardware card without a word. Review 2394's U05 found neither half; ADR 4049
//! chose the pin over the lock.

use std::path::Path;

#[test]
fn every_window_the_drive_starts_draws_on_pinned_software_vulkan() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the conformance crate is two directories below the repository root");
    let script = std::fs::read_to_string(root.join("tools/drive-windows.sh"))
        .expect("tools/drive-windows.sh reads");
    let lines: Vec<&str> = script.lines().collect();
    let pin = lines
        .iter()
        .position(|line| {
            line.starts_with("export ")
                && line.contains("WGPU_BACKEND=vulkan")
                && line.contains("VK_ICD_FILENAMES=")
        })
        .expect("the drive exports WGPU_BACKEND=vulkan and VK_ICD_FILENAMES on one line");
    assert!(
        lines[..pin]
            .iter()
            .any(|line| line.trim_start().starts_with("LAVAPIPE=") && line.contains("lvp_icd.json")),
        "the driver file the pin names is lavapipe's"
    );
    // Every launch reads `$BIN/<window>`; the pin is exported before the first, and nothing after
    // it takes either half away.
    let first_launch = lines
        .iter()
        .position(|line| line.contains("\"$BIN/$WINDOW\"") && !line.contains("[ -x"))
        .expect("the drive launches its windows from $BIN");
    assert!(
        pin < first_launch,
        "the pin is exported after a window starts"
    );
    for (at, line) in lines.iter().enumerate().skip(pin.saturating_add(1)) {
        assert!(
            !line.contains("-u VK_ICD_FILENAMES")
                && !line.contains("-u WGPU_BACKEND")
                && !line.contains("unset VK_ICD_FILENAMES")
                && !line.contains("unset WGPU_BACKEND")
                && !line.contains("VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon"),
            "tools/drive-windows.sh line {}: a window started without the software pin",
            at.saturating_add(1)
        );
    }
}
