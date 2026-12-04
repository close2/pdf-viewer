Status: complete
Given: 2026-12-04, in conversation — transcribed by the round
Owes: allow checked document-chosen requests (form `/F`, Annex O `fdf=`, signature-policy fetches) to use a proxy only when explicitly configured in this program's own settings (never from environment variables `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`), with the user prompt naming the proxy as the address reached; keep no-proxy default otherwise (ADR 4436 / A1755)

> Q1845 agreed

Reading: Option 3 is chosen. Ignore environment proxy variables on checked document-chosen URLs (preserving A1755's post-DNS SSRF protection by default), and use a proxy only when the reader explicitly configures one in this program's own settings, naming the proxy in the prompt so a document still cannot steer requests unasked.
