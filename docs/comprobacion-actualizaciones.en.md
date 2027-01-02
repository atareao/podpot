# Checking for updates without downloading

[Español](comprobacion-actualizaciones.md)

Status: done in PR 4 of phase 5, with updating
from the list and the periodic check in PR 5
—see `docs/actualizacion-global-periodica.en.md`—; the
manual rollback in PR 6 —see
`docs/vuelta-atras-manual.en.md`— and the automatic one in
PR 7, with phase 5 closed in `development` when
its closure was merged. The release gate remains
open without exception: none of this authorises merging into
`main` or publishing a release until the example is tested on
Lorenzo's machine —checking against his
real registries included—, the real lightness is measured there
also during a check, and his
express approval is obtained.

The *Updates* page gains checking without
downloading: the *Check for updates* button lists
each service as *update available*, *up to date*
or *not checkable* with a reason and a way out. Checking does not
download layers, does not run `.image` units, does not
build `.build` and does not restart anything. From the list, what is
selected or everything available is updated with an exact
plan, and the periodic check repeats the check according to
Settings. It does not ask for
reauthentication, because it touches nothing.

## How each path is checked

- **Registry**: a direct client of the registry v2 API,
  because the distribution compat endpoint
  does not exist on the Podman 5.2 floor. A manifest
  headers request with fallback to a GET capped at
  4 MiB if the registry does not accept the first one, `Accept`
  for OCI and Docker index and manifest, and the digest from the
  `Docker-Content-Digest` header or calculated with
  SHA-256 of the body if it is missing. The comparable digest is
  that of the index or list the registry returns for
  the tag, checked against the local repository
  digests of the same repository. If there is only a
  platform digest or it does not match safely,
  the result is not checkable, stated as such, never an
  invented available. Stopped and with no image on disk,
  with a known remote digest, it is available without
  downloading: downloading is exactly what is missing, and it is stated
  that way.
- **Token and credentials**: if the registry asks for a token,
  its Bearer challenge is followed exactly once. The
  credential comes only from the declared and
  reachable `AuthFile=` —from the service or from the `.image` that
  feeds it— or from the user's authentication file
  if it is mounted at the known Podman and
  Docker paths. It lives in memory during the flow and never
  enters the log, errors or state. Declared and not
  reachable is not checkable, with the exact mount or
  the `.image` way out, as in Update; anonymous is not faked.
- **Redirects and rate**: they are followed by hand, at most
  five, only to HTTPS except for a loopback registry, and without
  credential or token to another host. HTTPS always except
  loopback, where HTTP is fine. A 20-second deadline per
  source, four sources at a time and serialisation per
  registry. A rate limit is respected by not
  retrying: it is shown with its `Retry-After` if
  it comes. Errors classified by service: rate
  limit, credential rejected, not found, registry
  down or deadline, unusable response.
- **Short name and pinned digest**: an unqualified image
  is not checkable, stated as such, because Podman would
  resolve it with its unqualified-registries configuration,
  which podpot does not read; the way out is to
  qualify it. Deduplicating sources is not resolving: the
  short name is not merged with its qualified form.
  A reference pinned by digest is up to date if the
  local image matches that digest and not checkable if
  there is no local image to confirm it; never
  available.
- **`local`**: the resolved local image of
  the declared reference is compared with the one the container
  uses; if they differ there is a local update available
  not yet applied. Stopped with its image on disk it is up to date
  without starting anything.
- **`.image`**: first the local side —*downloaded and not
  applied* if the image on disk differs from the container's— and
  also its registry reference via the v2 path without running the
  unit: *in the registry and not downloaded* if there is a new digest
  over the resolved one. The two are distinguished in the list.
- **`.build`**: its resulting image on
  disk is compared with the container's. With no newly built
  image that differs, not checkable without building,
  stated just like that; the way out is to use Build and check
  again.

Sources are deduplicated as in Update: two services
with the same qualified image are checked once and
the result is attributed to each one. The stopped service
is checked just the same against its declared image, and
podpot's own enters the list as one more service,
because checking cuts nothing off.

## Dry run, badge and state

The timer's dry-run check is born here with
the same engine, scoped to services with an effective
`registry` or `local` policy: what is declared pending
application does not enter, because the timer applies the
container's tag, and the page says so.

The last check is recorded in the persistent
state `~/.local/state/podpot/update-state.toml`,
separate from Settings and with no database, with a summary
by counts and a result per service. Without a mount or with
a conflict, the check works and says it could not
record, with the exact mount; without recording there is no faked
badge. The *Update available* badge lives on the
card —aggregated with a count— and on the service row, and
expires on its own when a check finds it up to date, when it is updated or when
the declared image changes: it comes from the recorded state
checked against the current snapshot.

Checking is background work with a global
exclusion key, followed through the jobs channel; the
detailed list is read from
`GET /api/v1/auto-update/check` and launched with
`POST /api/v1/auto-update/check` or, as a dry run, with
`POST /api/v1/auto-update/timer/dry-run`, closed
bodies and no reauthentication.

## Log

The manual check and the dry run stay in latest
actions with one summary line —available, up to date,
not checkable—, never one per service and never with
credentials or a URL with a token.
