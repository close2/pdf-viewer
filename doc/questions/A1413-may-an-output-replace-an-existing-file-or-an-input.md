Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: amend RFC 0002 section 4.3 and `quorra-transform` output handling to refuse overwriting an input (by device+inode) without `--replace-input`, continue overwriting other explicitly named `-o` targets, and never overwrite existing files with document-chosen names (closing audit 2397 findings C01 and C02)

> Q1413: your recommendation

Reading: Option 1 is chosen:
- Never replace an input file (matched by device and inode, catching symlinks and hardlinks): treat an output equal to an input as a usage error unless `--replace-input` is explicitly passed (matching `qpdf`).
- Explicitly named `-o` targets that are not inputs continue to replace any existing file without requiring `--force` (avoiding training users to pass `--force` reflexively, which would defeat the input-overwrite guard).
- Document-chosen output names (such as `attachments --save-all -o ./`) never replace an existing file on disk.
