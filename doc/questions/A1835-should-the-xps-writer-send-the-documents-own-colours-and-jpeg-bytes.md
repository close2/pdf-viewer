Status: complete
Given: 2026-12-04, in conversation — transcribed by the round
Owes: keep the oracle's sRGB as the XPS writer's default and add `--native-colour` (CMYK / N-channel / spot via ECMA-388 §15.1 ICC profiles, each colour space its own ADR) as a later opt-in option; make JPEG handling configurable with PNG as the default (preserving Principle 3 confinement) and an opt-in passthrough flag (e.g. `--jpeg-passthrough`) that passes `DCTDecode` bytes through only after `pdf-sandbox` has decoded/validated them once (where colour space, `/Decode`, and masking allow)

> agreed

Reading:
1. **Native colour:** sRGB by default (matching the screen/oracle and working reliably across consumer Windows v3/v4 drivers), with `--native-colour` as an opt-in option later (each colour space its own ADR).
2. **JPEG (`DCTDecode`) bytes:** Configurable. Default to PNG always (ADR 4426, keeping untrusted PDF JPEG bytes away from Windows' JPEG decoder under Principle 3), with an opt-in passthrough option (e.g. `--jpeg-passthrough`) that forwards `DCTDecode` bytes only after this tree has decoded and validated them once in `pdf-sandbox` (when colour space, `/Decode`, and masking allow).
