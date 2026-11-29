# 4042 — A worker's image names are checked, not trusted

Session 2400. Status: **accepted**. Context: review 2385 finding W04; RFC 0003 section 6.

`pdf-vfs` listed the names a worker gave a page's extracted images as directory entries and used
them as cache keys after a UTF-8 check alone, so `..`, `a/b`, an empty name or one with an escape
would be listed, and `a/b` would land at another path's cache key; two equal names collapsed in the
decoder's map, silently.

The names are `pdf_transform::images`'s own, made from a pattern and the page's numbers, so an
honest worker's are already ordinary. They are therefore **checked rather than cleaned**: an
answer is refused whole, by name, when one of its names is not what `safe_name` would make of it,
begins with a dot, or holds a character `untrusted::escaped` names; and the wire decoder refuses a
`FILES` answer that sends one name twice (`WireError::Repeated`). Attachment names, which are a
document's words, are still cleaned and kept, as before.
