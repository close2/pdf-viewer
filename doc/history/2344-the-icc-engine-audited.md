# 2344 — The ICC engine and the conversion routes, audited

A read-only round on main at `1acbe1ef0` that built nothing, worked in the worktree
`pdf-viewer-audit3`. It audited `pdf-colour`'s ICC engine against ISO 32000-2 §8.6.5.5, §8.6.5.8,
§8.6.5.9 and §10.3, ICC.1:2022, ICC.2:2023 and ISO/CD 18619. It also checked the device-family
order of §8.6.5.6, §11.7.2, §14.11.5 and §10.4.2. The review is
`doc/reviews/2344-icc-engine-audit.md`, and its findings are in
`doc/reviews/2344-icc-engine-audit/findings.json`: 11 findings, 1 high, 4 medium and 6 low.

- **I01.** An `mAB ` tag with no CLUT (B curves only) returns zero for every colour.
- **I02.** `mAB ` tags with M curves or a matrix, and `mBA ` tags with no CLUT, are refused. A v4
  profile then falls to `/Alternate`.
- **I03, I04.** A v4 `mft2` Lab table decodes with the v4 code where lut16 is always the legacy one.
  A grey TRC under a Lab PCS is read as Y.
- **I05.** A missing intent table falls back to `A2B1`, where ICC.1 clause 8.10.2 says `A2B0`.
- **I06 to I11.** A table's shape is not matched to the header. Missing TRCs become linear.
  iccMAX and other device classes are taken as v4 against D50. A matrix profile's BPC round trip
  is broken. A profile can amplify its own size uncharged. The CLUT interpolation is not
  documented as a choice.
- **What holds.** The parse bounds, both curve types, `mft1`, `mft2` and `mBA ` read in order, the
  XYZ encoding and the D50 white, absolute colorimetric, ISO/CD 18619's source black point, and
  the Default, group, intent and device order.

Reviews 2307 to 2343 were checked for overlap, and nothing was filed twice. 2333 K01 to K05,
2308 T01 and D01 to D04, and 2327-H02 are cited where they border on a finding. No owner question
was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
