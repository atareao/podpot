# podpot

[Español](README.es.md)

Web panel to manage **Podman Quadlets** on the rootless systemd user instance.

Backend in **Rust + Axum** (`backend/`), frontend in **React + Ant Design**
(`frontend/`). It talks to systemd over **D-Bus** (`org.freedesktop.systemd1`).

## Current state, honestly

What podpot is today:

- A rootless panel that discovers Quadlet files in the root of
  `~/.config/containers/systemd` (no recursion, no drop-ins) and shows
  the house as three truths —file, systemd, Podman— with discrepancies
  explained instead of hidden. A layer that does not answer is declared
  degraded; states are never invented.
- Cards grouped only by the fixed `Label=podpot.stack=<name>` label on
  `.container` files; an unlabelled container gets its own card.
  Resources (`.volume`, `.network`, `.image`, `.build`) have no owner:
  each exists once with its own sheet, is referenced from the cards
  that use it, and is marked shared —with whom— when several do.
  Podman objects with no Quadlet file show in a read-only externals
  zone, and unsupported files (`.pod`, `.kube`, `.artifact`) show with
  their reason and no actions.
- Start, stop and restart per card act only on its containers, with a
  per-service result; a partial outcome is never summarised as success,
  and anything blocked says why and does not run. Shared resources are
  respected and managed from their own sheet.
- A creation page with three paths —new card, service in an existing
  card, resource— ending in the editor with a minimal template
  preloaded and the label already set where it belongs, starting
  nothing on creation. Search, type and state filters share one line.
- A text editor on a lazy route with a safe save: it validates with
  the Quadlet generator in context before touching the file, blocks
  on-disk conflicts showing the diff, copies the previous version
  outside the root with restore from the sheet, saves atomically,
  reloads without restarting and marks the change pending apply with
  a button that restarts only affected services that were already
  running. With no generator reachable the Quadlet editor is read-only
  and says which mount is missing. Referenced files resolve against
  the model —never a free path from the client— and any accessible
  one edits with the same net, secrets included: step-up also on
  open, backup, fingerprint conflict and atomic save, but no
  generator and no reload; a symlink edits its target and says so,
  and an unreachable reference names the exact mount that is missing.
  Podpot's own Quadlet edits validated
  without applying until the next restart. Moving a service between
  cards, taking it out to its own card by removing the label, and
  renaming a whole card rewrite only the `Label=podpot.stack=...`
  line of each affected file, byte for byte elsewhere: an exact plan
  with fingerprints and any join to an existing card is shown before
  confirming, the whole set validates in one generator context,
  every file is backed up, one reload happens and nothing restarts;
  a mid-write failure restores what was written and says partial
  with its list. Podpot's own card cannot be moved, renamed or
  joined. Deleting is layered with an exact confirmation: a
  service or card stops its containers, deletes only its
  `.container` files with a prior backup and one reload, and keeps
  volumes, networks and images; a referenced resource cannot be
  deleted and says who uses it; a free resource deletes only its
  file by default, and the real object needs a separate unchecked
  box —a real volume also needs its exact name typed—. The phase 0 lock stays
  intact: allowlist, 7-day session, CSRF header, allowed hosts and
  step-up reauthentication. Logs come from journald per card —one
  shared reader, ring buffer, resume without duplicates, filter,
  search and download in the viewer; without the journal mounted
  they open degraded and say the exact mount that is missing, with
  no fallback to the Podman API—, and live state over SSE. See
  [`docs/logs-journald.en.md`](docs/logs-journald.en.md).
  Actions run as background jobs: `202` with the job when the
  preflight passes, `200` with the blocked result when it does
  not, serialised per card, cancellable while queued, with
  progress over SSE and output mixed into the card logs. See
  [`docs/trabajos-de-accion.en.md`](docs/trabajos-de-accion.en.md). Down per card stops its containers and removes
  only the network no other card uses, with an exact-plan
  confirmation listing what is kept —volumes, images and
  files always— and step-up reauthentication; the removed
  network comes back on start because its file is untouched.
  See [`docs/down-con-lista-exacta.en.md`](docs/down-con-lista-exacta.en.md). Build per card builds the images of the `.build`
  files it references —deduplicated, shared ones warning which
  other cards they affect— and restarts no container; the new
  image applies on the next restart, and a card with no `.build`
  shows the button disabled with the reason. The `.build` record
  builds through the same path. See
  [`docs/build-separado.en.md`](docs/build-separado.en.md).
  Update per card pulls registry images, downloads referenced
  `.image` files and builds referenced `.build` files
  —deduplicated, shared ones warning which other cards they
  affect—, then restarts only what was running and changed
  digest; a stopped card stays stopped, a failed pull names
  its service without restarting it half-updated, and the old
  image stays on disk as an orphan for cleanup. A registry
  service declaring `AuthFile=` is blocked with the way out
  named, because the API pull does not inherit that
  credential. The `.image` record downloads through the same
  path without restarting anything. See
  [`docs/update-manual.en.md`](docs/update-manual.en.md).
  Every action —start, stop, restart, Down, Build, Update,
  create, edit, restore, move, rename, delete, cancel, sign
  in, sign out and allowlist denials— is recorded in podpot's
  own journal with actor, action, target and result, never
  edited content or secrets, and the panel shows the last 100
  read back from that journal; without the journal reachable
  it shows only since startup and says so with the missing
  mount. See
  [`docs/ultimas-acciones.en.md`](docs/ultimas-acciones.en.md). An optional generic webhook posts JSON when a
  governed service fails and when it recovers —once per
  transition, never for the initial state or routine
  restarts, with one retry at most and the outcome in last
  actions—; without a URL podpot calls nobody. The URL lives
  in Settings and applies on save without restarting, with
  `PODPOT_WEBHOOK_URL` kept only as a legacy seed. See
  [`docs/webhook.en.md`](docs/webhook.en.md).

Usage is sampled only while someone watches: opening the panel
wakes the collector, CPU and memory show per card, service and
external every 2 seconds with a hand-drawn 2-minute chart on the
card and the service record, partials and absences are stated
with their counts and reasons, and leaving the panel lets the
collector sleep. See
[`docs/consumo-colector.en.md`](docs/consumo-colector.en.md).

The terminal is in: a WebSocket behind the lock with
recent re-authentication opens a shell inside a running
service container —probed in fixed order, never invented,
never on the host, never on externals or on podpot's own
card—, one session per service and four in total, dying with
the tab and recorded without anything typed. The panel offers
it per service, on the card and on its record, disabled with
the reason written next to it when stopped, failed or its
own, with xterm.js loaded only when the dialog opens and a
readable diagnosis when an opening is refused. See
[`docs/terminal-backend.en.md`](docs/terminal-backend.en.md).

Reference-safe cleanup is in: only real orphans per
category with an exact list, estimated or unknown space,
volumes with a typed name, re-authentication and a
per-item partial without forcing; anything a Quadlet
references stays out running or not, and externals leave
only through this page. See
[`docs/limpieza-protegida.en.md`](docs/limpieza-protegida.en.md).

Settings are in: preferences persist in HOME
(`~/.config/podpot/settings.toml`), apply without restarting
and show where each value came from, with update state kept
separately and no database; without HOME mounted the
page is read-only and names the exact mount. The default
auto-update policy governs new services and can be
applied to existing ones with an exact list; periodic
checking, the rollback retention and the automatic
rollback window already govern. See
[`docs/ajustes.en.md`](docs/ajustes.en.md).

Governed auto-update policy is in: every service and
card shows declared against effective policy —mixed
said mixed, pending until the container is recreated—,
and a switch writes or removes `AutoUpdate=` with an
exact plan, generator validation, prior copies and one
reload, restarting and downloading nothing. Podman
still does the updating, and its native timer is now
governed from the panel too: the updates page shows its
state and calendar, enables or stops it, changes its
daily time with podpot's own drop-in and launches the
immediate run as a job, with degraded states said with
their manual remedy and image pruning read from the
service command or said unknown. podpot never enables
the policy on itself from the panel. See
[`docs/politica-autoactualizacion.en.md`](docs/politica-autoactualizacion.en.md)
and
[`docs/temporizador-autoactualizacion.en.md`](docs/temporizador-autoactualizacion.en.md). Checking without downloading is in too: it
lists available, up to date and not checkable with
reason and remedy —registry through the direct v2 API
with token flow and credentials only from a reachable
declared `AuthFile=` or the mounted user auth file,
local comparison for `local`, `.image` and `.build`
executing nothing—, a mark on card and service that
expires on its own, the last check recorded in the
persistent state and the timer dry run over effective
policies, with no reauthentication. Updating selected
services or everything available from that list is in
too, with an exact confirmed plan, the self service only
when expressly selected, stopped services staying
stopped and the previous image recorded and protected
in cleanup; periodic checking repeats on the Settings
schedule, coordinates with the native timer and can
notify once per new digest. Manual rollback is in too:
the service sheet retags the recorded previous image
with the declared reference without editing the Quadlet,
restarts only what was running, marks the update
reverted and blocks the candidate in checking and global
updating until the Settings retention expires or the
rollback is discarded, with cleanup never offering the
protected previous image. Automatic rollback is in too:
after an update the service is watched for the Settings
window and, on a failed unit, a restart loop or an
unhealthy healthcheck after its declared start period,
podpot rolls back on its own and notifies through the
webhook, with bounded watching that sleeps outside the
window. See
[`docs/comprobacion-actualizaciones.en.md`](docs/comprobacion-actualizaciones.en.md),
[`docs/actualizacion-global-periodica.en.md`](docs/actualizacion-global-periodica.en.md),
[`docs/vuelta-atras-manual.en.md`](docs/vuelta-atras-manual.en.md)
and [`docs/vuelta-atras-automatica.en.md`](docs/vuelta-atras-automatica.en.md).

The full specified deployment is in too: the example
Quadlet mounts the whole HOME read-write at the same path
inside and out plus the user runtime directory —bus and
Podman socket—, with journal, host generator and timezone
commented read-only, no SELinux relabelling by default
and every missing piece degraded and said with its exact
remedy. The generator is the host one mounted, never a
packaged one: undeclared, the known paths are probed and
the deployment zone on the main screen says which one
answers, with what version and whether it differs from
the server; self identity is also recognised without
declaring it —own container crossed with the inventory—,
with the declared one ruling and the union protected on
conflict; and the SELinux mode is read and shown with its
diagnosis and exits without disabling it. See
[`docs/despliegue.en.md`](docs/despliegue.en.md).
Prepared publishing is in too, without publishing
anything: the image lives on GHCR with exact version
tags and `latest`, amd64 only, semantic versioning with
minor on breaking while the major is 0 and manual
updating; the updates page checks podpot's own version
only when its button is pressed —latest digest and tags
from its declared image repository, nothing downloaded,
no automatic notice— and the manual update and rollback
procedure is written down, with the release workflow
audited in dry run and the changes it needs listed for
the web interface. See
[`docs/publicacion.en.md`](docs/publicacion.en.md).
The whole panel is bilingual: dictionaries by language
and zone with typed keys —cards and detail, editor,
create, dialogs, cleanup, updates, terminal, logs and
user errors by code, with raw tool output shown as it
comes—, a language preference in Settings and a header
selector applied instantly without restarting. The
living guides are bilingual too: this README is the
main door, the Spanish version is linked at the top,
and every living guide has its twin in the other
language, linked at the top of both and guarded for
parity. Historical and internal documents stay in
Spanish with an archive note, not faked bilingual.
What podpot is **not** yet: a release.
Phases 0
(security and publishing), 1 (the new model), 2 (safe
editor and layered lifecycle), 3 (complete actions and
journald logs), 4 (usage, terminal and protected
cleanup), 5 (governed updates and settings) and 6
(full specified deployment and bilingual panel and
guides) are closed in `development` when this closeout
merges. See
`plans/PLAN-033-ARCHIVED.md`,
`plans/PLAN-034-ARCHIVED.md`, `plans/PLAN-035-ARCHIVED.md`,
`plans/PLAN-036-ARCHIVED.md`, `plans/PLAN-037-ARCHIVED.md`,
`plans/PLAN-038-ARCHIVED.md`
and the editor guide
[`docs/editor-seguro.en.md`](docs/editor-seguro.en.md).
What is left is the release gate: proving the full
example on a real machine, measuring lightness there
with all its conditions, filling in the table and
approving a release expressly.
None of this authorises a release: the example Quadlet still
has to be proven on a real machine —mounted generator and
mounted journal read for real, usage and terminal against
real Podman, cleanup without touching anything referenced
at home, the whole HOME mounted with referenced files
spread across it editable, settings persisted in HOME and
policy changed against real Podman with the effective
label checked after recreating, timer against real
systemd, checking against real registries, global
updating and manual and automatic rollback against real
Podman and cleanup never offering the protected previous
image and the version button against real GHCR
included—, lightness measured there at rest, while
watching, with periodic checking armed, during a check
and with rollback watching in its window, the lightness
table filled in, and a release approved expressly.

Coming from prefix grouping or `groups.toml`? The migration guide is
[`docs/migracion-fase-1.md`](docs/migracion-fase-1.md) (Spanish): label
each `.container` by hand, expect own cards until you do, and note the
old units API is gone.

## Warnings before you run it

- **The exposure guard is enforced at startup.** Without OIDC podpot only
  starts on loopback (`127.0.0.0/8`, `::1`). Listening anywhere else —
  including `0.0.0.0` inside a container, even if the port is published only
  on the host loopback — requires complete OIDC, a non-empty allowlist
  (`PODPOT_ALLOWED_USERS` or `PODPOT_ALLOWED_GROUPS`), allowed hosts
  (`PODPOT_ALLOWED_HOSTS`), an HTTPS redirect and both secrets mounted as
  files (`PODPOT_OIDC_CLIENT_SECRET_FILE`, `PODPOT_SECRET_FILE`); secrets
  from the environment are rejected outside loopback.
- **Authenticating is not enough.** The allowlist is applied at sign-in and
  revalidated on every request: a user matches by exact `sub`, by verified
  email or by group (`openid email groups` scopes). If your provider lets
  you untick the `groups` scope and your allowlist is groups-only, unticking
  it means no entry — grant the scope or allowlist by user. Sessions last
  7 days, sliding-renewed in their last 24 hours; signing out invalidates
  the session server-side while the process lives. There are no roles:
  everyone allowed can do everything.
- **The HTTP surface is hardened.** Every request must carry an allowed
  `Host` (`PODPOT_ALLOWED_HOSTS` or loopback); mutations require the
  `x-podpot-request: 1` header, so API clients that mutated with only a
  cookie must add it; a foreign `Origin` on mutations and SSE is
  rejected; responses carry a restrictive CSP and security headers
  (HSTS only with an HTTPS redirect); API bodies are capped at 1 MiB;
  and public health reports only status and auth mode. A reverse proxy
  must preserve the public `Host`, declared in `PODPOT_ALLOWED_HOSTS`.
- **Delicate actions ask again.** Saving, creating or restoring in the
  editor, moving or renaming by label, deleting a Quadlet and
  restarting podpot's own declared unit
  require an authentication no older than 15 minutes; otherwise the API
  answers `403 reauth_required` and the panel sends you through step-up
  reauthentication (`prompt=login`, `max_age=0`) with a validated local
  return and the editor draft kept in the tab. The action is never
  replayed automatically: you confirm it again. Starting, stopping and
  restarting ordinary units do not ask.
- **No reachable generator, no save.** Saving validates with the host
  Quadlet generator in `--dryrun` in context; if the container cannot
  reach it, the editor opens read-only saying which mount is missing
  (`PODPOT_QUADLET_GENERATOR`, see the example Quadlet). Opening and
  reading still work.
- **Declare podpot's own identity** with both `PODPOT_SELF_UNIT` and
  `PODPOT_SELF_QUADLET` (declaring only one is a startup error). Its unit
  cannot be stopped, its Quadlet cannot be deleted and its card
  cannot be moved, renamed or joined from the panel
  (`403 protected_unit`); editing it is allowed validated without
  applying until the next restart, and restarting it asks for step-up.
  Without a declaration podpot does not guess by name.
- Actions and logs only work on what is discovered in the root: a file
  the model does not know, or a unit generated from another path, is
  `404 unit_not_found`, even if systemd knows the unit. The fake systemd
  backend (`PODPOT_SYSTEMD=fake`) exists only in debug builds and tests;
  a release binary refuses to start with it.

## Deployment

The only documented deployment path is podpot's own Quadlet:
[`examples/podpot.container`](examples/podpot.container). Copy it to
`~/.config/containers/systemd/podpot.container`, replace every example
value (issuer, client ID, redirect, allowlist, hosts), create the two
Podman secrets it mounts as files, and reload the user manager:

```sh
podman secret create podpot-oidc-client-secret -
podman secret create podpot-session-secret -
systemctl --user daemon-reload
systemctl --user start podpot.service
```

Inside the container podpot listens on `0.0.0.0:8080`, so complete OIDC
is mandatory even though the example publishes the port only on
`127.0.0.1` for your reverse proxy. The proxy must preserve the public
`Host` declared in `PODPOT_ALLOWED_HOSTS`; publishing on a VPN address
instead is your call and does not turn OIDC off. Pin an image version or
digest in production and update by hand; podpot does not auto-update
itself. The image lives on GHCR
(`ghcr.io/atareao/podpot`, exact version tags and
`latest`, amd64 only) and until the first release past
the gate it may not exist there yet; registry,
versioning and rollback are in
[`docs/publicacion.en.md`](docs/publicacion.en.md). The example mounts the whole HOME read-write at the same
path inside and out plus the user runtime directory; the
deployment guide is
[`docs/despliegue.en.md`](docs/despliegue.en.md), with
what each mount is for, what degrades without it and
SELinux without relabelling by default. The mounted
Podman socket plus HOME in writing amounts in practice to
acting as your rootless user, which is exactly why the
allowlist is not optional.

Coming from compose, SQLite or optional OIDC? The migration guide is
[`docs/migracion-fase-0.md`](docs/migracion-fase-0.md) (Spanish): stop the
old deployment, drop `DATABASE_URL`, create the secrets, register the
exact HTTPS redirect and expect a fresh login and the CSRF header in API
clients. Coming from prefix grouping, see the phase 1 guide linked
above. Lightness is measured and published, never promised:
[`docs/ligereza.en.md`](docs/ligereza.en.md) holds the method and the
baseline table.

## Development

Local development on loopback needs no OIDC: `just dev` for the backend
and `just ui-dev` for the panel. Anything listening beyond loopback
requires the full lock described above.

The `.justfile` is the entry point: `just --list`. Quality gates mirror CI:
`just check-all` for backend and frontend, `just publication-check` for the
publishing baseline. Conventions live in [AGENTS.md](AGENTS.md) and
[GIT_FLOW.md](GIT_FLOW.md).

## License

[MIT](LICENSE), Lorenzo Carbonell, 2026.
