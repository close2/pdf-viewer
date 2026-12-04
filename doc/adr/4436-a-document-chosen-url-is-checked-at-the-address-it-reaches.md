# 4436 — A document-chosen URL is checked at the address it reaches

Session 2521. Status: **accepted**, built. Context: review 2501-I02; `doc/questions/A1755`; ADR
1327 and `doc/questions/A130` (the host check before the TLS stack); RFC 6890 section 2.2.

## Context

`viewer_host::submit::check_url` checked a URL's shape and nothing about where it led. A form's
`/F`, an Annex O `fdf=` import, a signature policy's URL and the revocation locations a
certificate names could each name `localhost`, `169.254.169.254` or a private address, and the
request then went to a service on this machine or its network: at `warn` and `send` with nobody
told. The owner answered A1755: ask separately for the user-triggered requests, naming the address
class, at every level but `refuse`; refuse the revocation fetches by name, always.

## Decision

1. `submit::reach::reserved` classes an address by IANA's IPv4 and IPv6 Special-Purpose Address
   Registries (RFC 6890 section 2.2), taking each entry whose "Globally Reachable" is false, plus
   multicast and the deprecated site-local block: unspecified, loopback, link-local, private, or
   special-purpose, each named with its block and its defining document. An IPv4-mapped, NAT64
   (RFC 6052) or 6to4 address is judged by the IPv4 address it carries.
2. `transmit` and `fetch` take a `Reach`: `Public`, or `Agreed(addresses)`. The host is resolved
   (a literal without a query), every address is checked, and a name that resolves to any address
   the reach does not admit is stopped whole (`TransmitError::Reserved`), because which address a
   connection uses is the resolver's order. **The agent is then pinned to the checked addresses**
   (`reach::Pinned`, a `ureq` resolver that answers them), so nothing resolves the name a second
   time between the check and the connection. Redirects stay unfollowed (`max_redirects(0)`), so a
   redirect to a reserved address reaches nothing.
3. A stopped submission, import or signature-policy fetch comes back as `Reply::Ask(Unreached)`.
   Every window (the native one under GTK, Qt and the C ABI, the winit window, the confined window)
   puts `Unreached::question` up, which names each address, its class and its block; a yes is
   `Submitter::resend`, which admits exactly the addresses named, so a record that changed since is
   asked about again. A no says `Unreached::declined` and dispatches `Unreached::ended` (a
   submission's `Command::Unanswered`). The level was asked first, so at `ask` there are two
   questions; that is the separateness A1755 asked for.
4. A revocation fetch is always `Reach::Public`, and its stop is said as a refusal naming the
   class; it is never asked about.
5. Trusted lists (`trusted_list_fetch`) keep the unchecked path (`fetch_list`): their URLs are the
   European Commission's list and the lists it signs, not a document's.

## Consequences

- **No proxy on the checked path.** A proxy resolves the name on its own side, so the check would be
  of an address nothing connects to; the pinned agent is built with `proxy(None)`. A reader whose
  network allows the internet only through a proxy can no longer submit a form or fetch an import.
  That cost is put to the owner as Q1845.
- The resolution runs on the request's thread through `std`'s resolver, outside `TIMEOUT`; the
  system resolver's own timeouts bound it.
- A revocation location on the loopback can no longer be fetched at all, so the window test that
  fetched one now asserts the refusal; what fetched material does is `viewer-core`'s
  `tests/fetched_revocation.rs`.
