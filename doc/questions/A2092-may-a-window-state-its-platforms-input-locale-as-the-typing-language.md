Status: complete
Given: 2026-12-08, in conversation — transcribed by the round
Owes: implement option 3 — on the first save in a window that would state a typing `/Lang`, prompt the user once offering the platform's input locale (`LC_CTYPE` on POSIX; overriding/disabling via `--typing-language` or `quorra_typing_language` still skips the prompt)

> Q2092: option 3

Reading: Option 3 is chosen. Do not silently declare the platform's input locale as `/Lang` without asking (which can mislabel bilingual users), and do not strip PDF/UA claims by default (Option 2). Prompt the user once on the first save that would declare a typing language, offering the platform's input locale as the pre-filled choice.
