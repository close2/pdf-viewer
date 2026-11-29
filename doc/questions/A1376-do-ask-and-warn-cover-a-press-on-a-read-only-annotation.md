Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: extend Operation::ChangeReadOnly at ask and warn so pressing a read-only non-widget annotation (such as a Link, where no fill follows) prompts at ask and warns at warn, while keeping widget annotations prompted cleanly once on fill/edit (option 2)

> Q1376: your recommendation

Reading:
Option 2. At `ask` and `warn` for `Operation::ChangeReadOnly`, prompt/warn on press for read-only non-widget annotations where no fill follows (such as `Link` annotations, which otherwise ran silently at `ask`/`warn`), while keeping widget annotations as in ADR 4007 so clicking into a read-only form widget and editing it prompts cleanly once on the fill rather than double-prompting.
