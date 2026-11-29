Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: report the ETSI TS 119 312 cryptographic suite assessment beside every anchored signature (not only EUTL-listed paths), refuse/downgrade by default any suite TS 119 312 lists as phased out by the best signature time so broken algorithms (MD5, SHA-1, short RSA keys) do not earn an unqualified valid verdict, and expose a TrustPolicy setting that relaxes this constraint when requested

> Q1172: your recommendation

Reading:
Option 2. Always print the ETSI TS 119 312 cryptographic assessment beside every anchored signature (including locally anchored/corporate paths), and by default refuse/downgrade any cryptographic suite that TS 119 312 lists as phased out by the best signature time so broken algorithms such as MD5, SHA-1, or short RSA keys cannot earn an unqualified *valid* verdict. Expose a `TrustPolicy` setting to relax this constraint when a host or user intentionally wants to accept legacy suites.
