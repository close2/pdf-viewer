Status: complete
Given: 2026-12-03, in conversation — transcribed by the round
Owes: check both URL literals and post-DNS resolved IP addresses against loopback, link-local, private, and unspecified ranges in `viewer_host::submit::check_url` / revocation fetches — ask the user separately naming the address class (even at `send`, never at `refuse`) for user-triggered form `/F` and Annex O `fdf=` URLs, and refuse unconditionally by name for automatic certificate revocation (CRL/OCSP) URLs (closing finding 2501-I02)

> Q1755: your recommendation

Reading: Split rule by caller class, checking both literal addresses and post-DNS resolved IPs against loopback, link-local (including `169.254.169.254`), private, and unspecified ranges:
- User-triggered document URLs (form submission `/F` and Annex O `fdf=`): Option 2 — ask separately at every level except `refuse`, naming the address class even at `send`, so local-server workflows remain possible without silent SSRF.
- Automatic certificate revocation URLs (CRL/OCSP from RFC 5280): Option 1 — refuse unconditionally by name at every level, since a reader cannot meaningfully judge a CA revocation URL targeting local/private addresses.
