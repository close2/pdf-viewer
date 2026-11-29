Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: amend RFC 0002 section 4.4 and `quorra-transform` CLI usage/exit-status handling to add exit status 5 (refused in part, some outputs written) and exit status 6 (internal/runtime failure — this program could not run), closing audit 2397 findings C08 and C14

> Q1412: agreed

Reading: Option 1 is chosen with sequential exit codes 5 and 6:
- Exit `5`: refused in part, with some outputs written (distinguishing partial output on disk from exit `4`, where nothing was written).
- Exit `6`: internal/runtime failure ("this program could not run" — e.g. missing confined worker, dead broker, thread spawn failure), distinguishing a broken deployment/environment from exit `2` ("this document defeated us") so batch callers halt instead of quarantining healthy documents.
