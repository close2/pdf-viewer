# 4253 — The KIO worker says what an overwrite does

Session 2454. Status: **accepted**. Context: ADR 4241 (`quorra_vfs_overwrite_meaning`), ADR 4155
(KIO's Overwrite flag is the core's `replace`), ADR 4233, ADR 4239.

A KIO `put` onto a page that exists fails with `ERR_FILE_ALREADY_EXIST`, KIO's canned code, and the
file manager then asks "replace?" in words of its own; a worker cannot word that dialogue. What it
can do is tell the job. `PdfWorker::sayWhatAnOverwriteDoes` asks the core's
`quorra_vfs_overwrite_meaning` and sends one `infoMessage` naming the path and what writing over it
stages — for a page, "puts every page of the copied document in this page's place, as one update
appended to the file" — in two places: before the refused `put` returns "already exists" (only for
`EEXIST`), so the question that follows is asked of a person the job has told, and before a `put`
with Overwrite commits. Where the core refuses or answers no verb, it says nothing, and the create's
own refusal speaks by name.

`infoMessage` rather than `warning`: nothing has happened yet, and the warning channel is a
commit's (the file's decision 3). `kio/test/drive_the_worker.cpp` prints what each job was told,
and `pdf-vfs-ffi`'s `the_kio_worker` holds both lines.
