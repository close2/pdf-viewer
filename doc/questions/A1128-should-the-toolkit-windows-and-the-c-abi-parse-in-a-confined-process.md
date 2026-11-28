Status: complete
Given: 2026-11-28, in conversation — transcribed by the round
Owes: measure option 1's launch_path and turn_path on the device (including cutting the large-document crossing via descriptor/mmap rather than copy), then make the confined host the default across the toolkit windows and C ABI with an explicit --in-process choice announced in the title and an ADR recording its cost (option 2)

> all others agreed (Q1128: Option 2, after measuring Option 1 with fd/mmap crossing for large files)

Reading:
Option 2, after measuring Option 1. Measure cold-open, time-to-first-page, and page-turn latency on the device for the confined host (including passing large documents via descriptor/`mmap` rather than copying bytes across a pipe), then make the confined boundary the default across `quorra`, `quorra-qt`, `quorra-gtk`, and `viewer-ffi` while keeping an explicit `--in-process` escape hatch announced in the window title (matching `quorra-transform --in-process`), with an ADR recording the in-process shortcut's security cost.
