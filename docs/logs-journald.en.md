# journald logs per card
[Español](logs-journald.md)

A card's logs come from journald by systemd unit, not from the
Podman API: they survive the deleted container and also carry
the lifecycle written by the user manager. podpot's action
output enters the same stream with a distinguishable action
origin, produced by the action jobs
(`docs/trabajos-de-accion.en.md`) and without being written to
the journal.

## How they are read

- One reader per card, shared among subscribers, with
  `journalctl --output=json --follow`, separate arguments and no
  shell: one `--user-unit=` per service and one `--directory=`
  per configured directory that exists.
- Initial tail of 200 lines, ring of 2,000 lines and 8 MiB per
  card, line trimmed to 8 KiB showing the trim.
- Resumption without duplicating: each line carries a sequence
  as the SSE `id` and reconnecting with `Last-Event-ID` replays
  only what follows; if it no longer links up, the stream
  announces a reset and serves the whole fresh tail.
- With no subscribers for 30 seconds the reader shuts down and
  the ring is released. With nobody watching, podpot does not
  read the journal.
- The viewer filters by service, searches over what is loaded
  and downloads what is visible, generated on the client.
  Opening from a service opens its card's viewer filtered;
  there is no second viewer and no second source.
- A service with a non-journald `LogDriver=` shows its mark in
  the viewer: its application output does not go to the journal
  and is not faked from another source.

## Setup and configuration

The image carries `journalctl` from the base distribution —it
lives in Debian's `systemd` package, some 15 MB installed with
its private library on bookworm amd64—. The host journal is
mounted read-only and at the same path, commented out in
`examples/podpot.container`:

```ini
# Volume=/run/log/journal:/run/log/journal:ro
# Volume=/var/log/journal:/var/log/journal:ro
```

Uncomment the directories that exist on your machine: volatile
in `/run`, persistent in `/var`. With none mounted, the logs
start degraded and stated as such in the viewer with the exact
mount that is missing, without going back to the Podman API.
Read permission depends on the distribution: your user journal
is read with `keep-id`; the system one may require a group or
an ACL.

Variables, only if your deployment reads from somewhere else:

- `PODPOT_JOURNALCTL`: absolute path of the binary. Undeclared,
  the `journalctl` from the `PATH` —the one in the image—.
- `PODPOT_JOURNAL_DIRS`: absolute directories separated by
  colons. Undeclared, `/run/log/journal` and
  `/var/log/journal`.

Declared empty or relative, they are a startup error that names
the variable. The binary or the directories not existing does
not prevent startup: the logs start degraded and stated as
such.

## API

`GET /api/v1/model/cards/{id}/logs/stream`, after the gate and
with the house SSE guards. `log` events per line —sequence,
time, service, unit, origin, priority, text and trim mark—,
`log-state` with the journal state and `log-reset` when what
follows is the whole fresh tail. An unknown card answers `404`
with `unit_not_found` without opening the stream. The old
per-entity route was removed: it is an API break and, while the
major version is 0, it bumps the minor in the release that
carries it.
