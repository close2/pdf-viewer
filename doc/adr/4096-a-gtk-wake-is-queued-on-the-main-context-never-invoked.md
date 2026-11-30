# 4096 — A GTK wake is queued on the main context, never invoked

Session 2415. Status: **accepted and built** in `crates/viewer-gtk/src/host.rs`
(`on_gtk_s_thread`), used by `host/pictures.rs`'s, `host/sounds.rs`'s and `host/drawing.rs`'s
wakes. Context: ADRs 2070, 3545, 3555.

## Context

The video decoding thread, the sound player's thread and the graphics device's thread each wake
the GTK window by a call that finds the window in a thread-local list on GTK's own thread. The call
was `glib::MainContext::default().invoke(f)`. glib's `invoke` runs `f` *at once, on the calling
thread*, wherever the context has no owner at that moment; only a context owned by another thread
gets the call queued.

`gtk4::Application::run` owns the default context for the whole run, so the program's own loop
never met this. A loop that turns the context one iteration at a time — the window tests'
`turn_until`, a host embedding the window in a loop of its own — leaves it unowned between
iterations, and then a wake:

- runs on the waking thread, whose thread-local list is empty, so the window is never looked at
  and the wake is lost; and
- owns the context while it runs, so GTK's thread panics at its next `idle_add_local` or
  `timeout_add_local` with "default main context already acquired by another thread".

Both were seen: 24 copies of the GTK poster test run side by side failed once with the panic in 72
runs (round 2415's record has the command).

## Decision

Every wake goes through one function, `on_gtk_s_thread`, which attaches an idle source to the
default context with `glib::idle_add_full` at `Priority::DEFAULT` — `invoke`'s own priority when it
queues — so the call always runs on the thread that turns the context, whoever owns it.

## Cost

A wake that arrives while GTK's thread is idle inside its own iteration is one source dispatch
later than an `invoke` that ran in place would have been. There is no such case in the program's
own loop, where `invoke` already queued.
