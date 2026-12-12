# 6925 — The writer refuses a real §7.3.3 cannot spell

Session 2840. Status: **accepted**. Context: ADR 3683 (a default appearance restated in §7.3.3's
syntax; the lexer holds a literal past `f64`'s range at `±f64::MAX`); ADR 3686 (`NonFinite` for a
writer's own operands); ADR 6901 (refusals carry their cause). Code: `object` and `real_number` in
`crates/pdf-syntax/src/write.rs`; `UpdateError::NonFinite`, `SerializeError::NonFinite`,
`LinearizeError::NonFinite`. Tests: `real_writer_refuses_a_value_section_7_3_3_cannot_spell`,
`an_update_holding_a_real_section_7_3_3_cannot_spell_is_refused`.

## Context

§7.3.3 writes a real as "one or more decimal digits with an optional sign and a leading,
trailing, or embedded PERIOD (2Eh) (decimal point)", which no infinity and no NaN can be.
`write::object`, public and infallible, wrote `0` for one: a number nobody stated, in a file that
reads back without complaint. A parsed `Object::Real` is always finite, so the value is one a
caller computed — a scale, a size, an entry built in code — and the caller is the one that knows
what it meant.

Two ways close it. **Unrepresentable at construction**: `Object::Real` holds a finite type, so a
non-finite value cannot be built. That moves the refusal to every site that computes a real, which
is right, but `Object::Real` is matched or built at about 117 places in nine crates, nearly all
of them reading parsed values that are already finite. **Refused by the writer**: `object` returns
`Result<(), NonFinite>`, the writers that already return a `Result` (`incremental_update`,
`serialize`, `serialize_linearized`) carry it in a variant of their own, and about fifteen callers
outside `pdf-syntax` handle it.

## Decision

The writer refuses. `write::object` returns `Result<(), NonFinite>` and writes reals through
`real_number`, the one formatter every writer of a computed number already used; the private
`real` and its `0` are gone. `UpdateError`, `SerializeError` and `LinearizeError` gain
`NonFinite(#[from] NonFinite)`. `NonFinite` compares by the value's bits, so a refusal of a NaN
equals itself and `UpdateError` stays `Eq`.

Each caller outside the crate says what a refusal means where it is met: an `Option` writer in
`pdf-archive-convert` declines (`.ok()?`), its statement and transfer writers refuse with
`UNWRITABLE_REAL`, `pdf-transform`'s inline image refuses the page by the entry's key,
`pdf-model`'s submission writes a §7.3.10 null in the object's place and says so in what it owes,
and a `Tf` size that will not spell builds no appearance.

## Consequences

The smaller change, and the honest one: no value is written as a number it is not, and the
refusal is typed at the one function every object passes through. A caller that writes only
parsed values handles a refusal it can show never comes, and says why at the site; a later
`Object::Real(Finite)` would remove those sites and is not foreclosed by this.
