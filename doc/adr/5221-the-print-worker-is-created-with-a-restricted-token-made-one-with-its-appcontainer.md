# 5221 — The print worker is created with a restricted token, made one with its AppContainer

Session 2627. Status: **accepted and built** (`abi::confine::restricted`, `process_created`,
`token_restricted`, `enables_privilege`; `confined::TokenAtStart`, `Token`, `Installed::token`;
the probe's `privilege` and `administrators` pairs). RFC 0017 section 4.4; `doc/todo/35`'s printer
item 1; ADRs 5157, 5159, 5197.

## Context

RFC 0017 section 4.4 lists a restricted token among what Windows offers, and `doc/todo/35` kept it
as its own step because with an `AppContainer` the two cannot be laid on separately: a process has
one primary token, and a container's is a lowbox token the system makes at creation from the token
the process is created with.

## Decision

1. **The token**: `CreateRestrictedToken`
   (<https://learn.microsoft.com/windows/win32/api/securitybaseapi/nf-securitybaseapi-createrestrictedtoken>)
   of the broker's own primary token, with `DISABLE_MAX_PRIVILEGE` (every privilege but
   `SeChangeNotifyPrivilege`, which the container's start needs to pass the traverse check, ADR
   5197) and `BUILTIN\Administrators` (`S-1-5-32-544`) deny-only. The system ignores a SID to
   disable that the token does not hold, so a standard user loses only privileges. **No restricting
   SID is added**: a restricting list is a third access check, which would have to grant every
   system DLL the worker loads, and the container's own check already decides those.
2. **One token**: the worker is created by `CreateProcessAsUserW`
   (<https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-createprocessasuserw>)
   with that token and the same attribute list as before, the security-capabilities attribute
   among it, so the container's token is made from the restricted one. A restricted version of the
   caller's own primary token needs no `SE_ASSIGNPRIMARYTOKEN_NAME`. `quorra-print` asks for it on
   every confined job; `TokenAtStart::Full` is the probe's control.
3. **Read back**: the worker reads its own `TokenPrivileges` (nothing but
   `SeChangeNotifyPrivilege`) and `TokenGroups` (no enabled `BUILTIN\Administrators`), and the report
   line names the layer as held or, with what the token holds, as open.

## Measured (the Windows 11 notebook, an elevated administrator over ssh, as CI's runner is)

- A container's token with the broker's own token held `SeChangeNotifyPrivilege` and
  `SeIncreaseWorkingSetPrivilege` (33) and no other; the restricted one held the first alone. So the
  probe asks to enable 33: `privilege-control` (container, full token) was given it, `privilege`
  (container, restricted) refused — at `OpenProcessToken` for adjustment, access denied, since an
  elevated token's owner is the administrators group the restriction makes deny-only.
- `administrators`: a file granting read to `S-1-5-32-544` and `S-1-15-2-1` alone was read by the
  control in the container (both halves of a container's access check passed) and refused under the
  restricted token. On an account whose administrators group is not enabled the control is refused
  too, and the probe reports the pair unjudged.
- The confined dry run of `form-in-form-without-resources.pdf` was byte-identical to `--unconfined`;
  warm `created` 6.5–7.2 ms, the same as without the token (ADR 5198).

## Consequences

- CI's confinement step expects the report to name the token, and the probe judges both pairs.
- Left in `doc/todo/35`: the dialog brokered, then the C ABI's worker.
