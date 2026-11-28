# Q1171: Which version of ETSI TS 119 172-4 should decide whether a signature is called qualified?

Asked by round 2319 (review 2319, finding 2319-G06). This blocks nothing. Until it is answered, the
level is decided as it is today, by V1.1.1.

## The situation

`doc/` holds two versions of TS 119 172-4: V1.1.1 and V1.2.1 (2026-02). Both have been there since
2026-10-28. The code that names a signature an EU qualified electronic signature or seal follows
V1.1.1 (ADRs 2866, 2872, 2897), and no ADR chose between the two. V1.2.1 changes what decides the
level:

- **REQ-4.2-03 h)** is new. The validation "shall enforce the presence of a signed reference or signed
  copy of the signing certificate". Today a signature without one can be named qualified.
- **REQ-4.2-03 c) ii)** now has two sets of applicability rules:
  - `id-etsi-sarc-realTimeReq`: revocation freshness of 24 hours, and a basic signature is
    acceptable.
  - `id-etsi-sarc-realTimeNotReq`: freshness 0, which is V1.1.1's only rule.
- **REQ-4.2-03 d)** is new. No constraints apply to an end-entity certificate that is a trust anchor.
- **REQ-4.4.2-03** is "Void". The tree's written reading of its silence (ADR 2866) is therefore moot.
- **REQ-4.5-01 a)'s scope text**, which the report prints verbatim, is V1.1.1's.

## The options

1. **V1.2.1 governs, with `realTimeNotReq` as the default rule set and `realTimeReq` as a host
   choice.** The default keeps today's freshness of 0, adds h) and d), drops REQ-4.4.2-03's
   reading, and moves the scope text to V1.2.1's. This is the round's recommendation: it is the
   current text of the standard, and principle 5 makes the text the truth.
2. **V1.2.1 governs, with `realTimeReq` as the default.** The program accepts the most signatures,
   and a qualified level may rest on revocation information issued up to 24 hours before the
   best signature time.
3. **V1.1.1 stays.** This is recorded in an ADR with the reason, so that a later audit does not
   reopen it.
