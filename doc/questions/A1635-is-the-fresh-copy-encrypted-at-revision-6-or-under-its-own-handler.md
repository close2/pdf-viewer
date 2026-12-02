Status: complete
Given: 2026-12-02, in conversation — transcribed by the round
Owes: implement option 3 — keep option 1 (preserving the source's revision 2–4 handler for 1-click "save a copy") as the default while offering option 2 (re-encrypt freshly at revision 6 / AES-256 via `Protect`, prompting for user/owner passwords) beside it in the same save-a-copy prompt, clearly labeling the legacy handler as weak/deprecated (naming RC4 / AES-128); update A1223 and ADR 4219 to record the decision

> Q1635: Agreed

Reading: Option 3 is chosen. Offer both choices in the same save-a-copy prompt: keeping the source's revision 2–4 handler by default so a reader who wants to save edits (or does not know the owner password) can do so in one step, alongside the option to re-encrypt freshly at revision 6 (`/V 5 /R 6`, AES-256) by setting passwords. The legacy option must be clearly labeled as weak/deprecated (naming RC4 or AES-128) so the user is not misled into assuming strong encryption.
