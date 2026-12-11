Status: complete
Given: 2026-12-11, in conversation — transcribed by the round
Owes: withdraw the `Unchecked` row `signatures/revocation-information-held-in-the-crls-member` and record an ADR stating the narrow reading (ISO 19005-2 Annex B.1 applies to 12.8.3.3.1 / 12.8.3.3.2's `adbe-revocationInfoArchival` signed attribute, leaving `SignedData.crls` outside the sentence)

> Q2291: agreed

Reading: Option 1 is chosen: the narrow reading. ISO 19005-2 Annex B.1's revocation sentence refers back to 12.8.3.3.1's recommendation (`adbe-revocationInfoArchival`), so a CRL held in CMS `SignedData.crls` lies outside it. Withdraw the `Unchecked` row and record the reading in an ADR.
