# 4391 — `JSON.parse` is screened for nesting before Boa parses it

Session 2514. Status: **accepted**. Context: review 2483 finding J05; ADR 1602 (a script's
nesting budget); ADR 1626 (a string compiled at run time meets the script text's budgets); ECMA-262
`JSON.parse`; principle 3.

Boa 0.22 implements `JSON.parse` by wrapping the text as a script and running the script parser
and compiler over it. These recurse once per nested bracket. The realm's
`ensure_can_compile_strings` screens `eval` and `Function`, but Boa does not call it for
`JSON.parse`. The review read this as an overflow: `JSON.parse` of two thousand `[` built at run
time would lose the worker. This round ran that script, with no guard, on a thread of 8 MiB
(`a_deep_json_text_is_a_typed_stop`, in a child process). It did not overflow. It ended
`Threw("SyntaxError: recursion limit exceeded at line 1 column 128 …")`: the parser counts its
own recursion against the realm's recursion limit and stops. That stop is still wrong in two ways.
It reports a budget as a malformed text, and a `catch` takes it.

**Decision.** `engine::guard` replaces `JSON.parse` before any script runs, just as it replaces
the sized built-ins. The replacement converts the text to a string once. It counts the text's
nesting as ECMA-404 defines it: `[` and `{` outside strings, with `\"` read as an escape. A text
nested deeper than `Budget::nesting` stops the run with `Exceeded::Nesting`, as an engine error
that `catch` passes over. Otherwise the replacement calls the original with that string. Brackets
inside a string do not count, so `["[[[…"]` parses. That is why the guard does not reuse
`too_deep`, which counts every bracket byte of a script's text. Deep JSON is valid JSON, so this
is a budget's refusal, said by name, and not a reading of ECMA-262.

**Left.** Whether `regress` recurses once per nested group when it compiles a `RegExp` is still
unread. The review names this as the same class of problem.
