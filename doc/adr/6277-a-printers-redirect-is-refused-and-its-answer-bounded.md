# 6277 — A printer's redirect is refused, and its answer bounded

Session 2759. Status: **accepted** and **built**. Context: CLAUDE.md principle 3; A130 / ADR 1327
(the host is checked before it enters TLS); ADR 1291 (`ureq`, `rustls` over `ring`); ADR 3911
(the IPP submission); review 2307 findings S07 and S08. Code:
`crates/viewer-host/src/print_submission.rs` (`Printer::send`, `http_address`, `ANSWER_LIMIT`),
`Cargo.toml` (`ipp` without `client`). Tests: `viewer-host` `print_submission::tests::`
`a_printer_s_redirect_is_not_followed`, `an_answer_past_the_limit_is_refused_rather_than_read`.

## Context

`Printer::accepts` and `Printer::submit` sent through `ipp`'s blocking client. That client builds
its own `ureq` agent with ureq's default of ten redirects and no way to change it, and reads the
answer with no limit. `viewer_host::submit`, which carries every other transmission, sets
`max_redirects(0)` and reads at most `RESPONSE_LIMIT`. A `302` from the printer went to a host
nobody checked. A `302` to `https://` reached a rustls connector with no provider, which panics in
the unconfined host. Plant on this base: a `302` to a second loopback listener reached it, and the
exchange waited the full minute for it to answer.

## Decision

1. **`ipp` encodes and parses; `ureq` sends, under `submit`'s rules.** `Printer::send` posts
   `IppRequestResponse::into_read` with an agent built as `submit::agent` builds one:
   `max_redirects(0)`, `http_status_as_error(false)`, one global timeout (`EXCHANGE`). A 3xx is
   `SubmissionError::Exchange`, naming the status and the `Location` it did not follow. Any other
   non-2xx is an exchange that failed. The body is parsed by `ipp::parser::IppParser`.
2. **The answer is read to `ANSWER_LIMIT`, one mebibyte, a choice.** RFC 8011 states no bound. What
   is asked is two attributes and a `job-id`, a few hundred bytes. A large print system's whole
   attribute set is tens of kilobytes. One byte more than the limit is refused, not truncated.
   This settles S08 as a consequence.
3. **`ipp` loses its `client` feature.** The client that followed redirects is no longer compiled.
   Its `ureq` and `base64` edges leave `Cargo.lock`. Nothing else in the tree used it.
4. **RFC 3510 section 4's mapping is written here.** `ipp://host/path` is
   `http://host:631/path`, with its own port where one is written. An `http` URI is sent as it is.

## Costs

`ipps://` stays refused by `Printer::at`, as ADR 3911 decided. The agent configures no TLS,
because nothing it may send to is `https`. A printer that moves behind a redirect must be named
again by the host. That is the rule: a redirect is a host the person did not choose.
S09 (`ipp` writes each length as `len as u16`) is untouched: it is inside `ipp`'s encoder.
