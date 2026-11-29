Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: amend RFC 0003 sections 4 and 5.2; bind `pages/` names to page identities until the next directory listing (per mount) with tombstones for deleted slots; allow printable UTF-8 for document-chosen attachment names (fixing audit 2395 findings F03 and F05)

> Q1404: agreed to both

Reading: Both recommendations are accepted:
1. Names under `pages/` stay bound to the pages they named until the directory is listed again (per mount), so multi-select deletion (`rm pages/0002.pdf pages/0005.pdf` or a file manager DeleteJob) deletes the pages the user saw. Deleted slots are tombstoned until the next listing so deleting or opening the same name again before re-listing returns `ENOENT` rather than shifting onto the next page; renumbering happens at the next directory listing. Insertion remains positional as RFC 0003 §5.2 specifies.
2. Printable UTF-8 is permitted for document-chosen names (attachments, e.g. `/UF`), while generated names remain ASCII (RFC 0003 §4: "every name this program generates is ASCII"). Path separators, NUL, control characters, and `.`/`..` remain forbidden.
