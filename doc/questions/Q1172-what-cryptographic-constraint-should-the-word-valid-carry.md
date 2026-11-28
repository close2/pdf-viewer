# Q1172: Should an MD5, SHA-1 or short-key signature still be called valid, and who decides?

Asked by round 2319 (review 2319, finding 2319-G09). This blocks nothing. Until it is answered, the
word is said as it is today, with the suite unmentioned unless the path is a listed one.

## The situation

ETSI EN 319 102-1 clause 5.1.4.3 makes cryptographic constraints an input to validation. The tree
states none:

- An MD5, SHA-1 or RIPEMD-160 digest reaches the word *valid*.
- An RSA key of any size does too. Moduli have a ceiling and no floor.

ISO 32000-2 deprecates MD5 and SHA-1 (Table 256's 2020 note) but does not forbid them. The tree
already assesses every suite against TS 119 312 (ADR 2896), but the result is printed only for a
signature whose path ends at a trusted list. A company signature that is locally valid gets no
sentence about its suite.

## The options

1. **Always report, never refuse by default.** Print the TS 119 312 assessment beside every
   anchored signature. Add a host setting for a cryptographic constraint (`TrustPolicy`), off by
   default, that turns a legacy or phased-out suite into a reservation. This is the round's
   recommendation. The reader learns the fact everywhere, and refusing stays a choice the host
   makes once, in one place.
2. **Refuse by default.** A suite TS 119 312 lists as phased out by the best signature time stops
   the word, and the setting relaxes this.
3. **Report only**, with no setting.
