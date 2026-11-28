# Q1156: Is a field's read-only flag, or a layer's lock, a restriction the reader can turn off?

Asked by round 2316 (review 2316, findings 2316-R01 and 2316-R02). This blocks nothing. Until it is
answered, both flags are obeyed at every level, as they are today.

## The situation

`CLAUDE.md` principle 3 says a restriction a document asserts over its reader "shall always be possible
to turn ... off" and has four levels. The tree routes seven sources through those levels in
`pdf_model::restriction`. Three flags that also limit what a person may do are obeyed with no level:

- **Table 227 bit 1, `ReadOnly`**: "the user may not change the value of the field". It is filtered
  inside `ViewState::set_field`. ADR 0120 decided that it "refuses a person and nothing else", so it is
  not a restriction.
- **Table 167 bit 7, an annotation's `ReadOnly`**: the annotation does not interact with the user. It is
  applied by ADR 3413's interaction gate.
- **Table 99's `/Locked`**: "The state of a locked group cannot be changed through the user interface".
  `ViewState::set_group` refuses it, without saying so.

Table 167 bit 10, `LockedContents`, says the same about a field's value as bit 1 does. The tree treats
it as a restriction with all four levels (ADR 3415). So the same request can be turned off when a widget
makes it and cannot when the field makes it.

## The options

1. **All three are restrictions.** Each gets a `Restriction` read by `asserted` and goes through the
   reader's level, which is `off` by default. At `off`, a person can type into a read-only field and
   switch a locked layer. The cost is that a calculated field becomes editable unless the reader sets
   FillInForm to `on`. This is the round's recommendation, because the owner's rule names "every"
   restriction, and the ReadOnly and LockedContents asymmetry is otherwise an accident a reader cannot
   explain.
2. **All three are a form's or a configuration's own behaviour, not restrictions.** They stay obeyed.
   The tree should then say so out loud when a person tries. Today the layer switch is silent (R01).
3. **As option 1, with `ReadOnly` defaulting to `on`** while the other restrictions default to `off`.
