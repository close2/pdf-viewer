# 4041 — The transform broker counts and names the outputs it opens

Session 2400. Status: **accepted**. Context: review 2385 finding W06; ADR 3812 (staged outputs).

The broker opened a staged file for every `SINK_OPEN` the `-o` fence admitted, with no count, and
kept each writer's descriptor until the worker closed it: a worker could exhaust the unconfined
broker's descriptors. One admitted name opened twice staged two hidden files, and the commit
renamed both onto the name, the last silently winning.

`OpenedSinks` holds a pass's names and how many are open. A name opened once in a pass is refused
the second time (`AlreadyExists`), and no more than 256 outputs are open at once
(`QuotaExceeded`): the verbs that write many write one per worker thread at a time, so 256 leaves
room for 256 hardware threads and stays a quarter below the usual 1 024 descriptors. How many
outputs a pass writes in all stays the verb's, as on the in-process route.
