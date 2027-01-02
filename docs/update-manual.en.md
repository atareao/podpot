# Manual Update per card

[Español](update-manual.md)

Update downloads and builds a card's images and restarts
only what was running and changed, as in dockrs. It is
manual and per card; updating selected ones or everything
available from the list and the periodic check live in
their guide —see
`docs/actualizacion-global-periodica.en.md`— and rollback,
manual and automatic, in theirs. Before downloading, the previous saved
image is noted down, protected in cleanup. The detail page
of an `.image` downloads through the same route without
restarting any service: applying the new image is the card's
Update or Restart.

## Plan and confirmation

- The **Update** button lives on the card and on its detail
  page. When it is opened, the plan is requested from the
  server and shown as it is before acting: per service its
  declared image, its route —registry download, download
  through its `.image`, build through its `.build` or local
  image already on disk—, whether it is running and the
  current resolved identifier if it is known; and the
  deduplicated sources, with whether they are shared, with
  which other cards and which services they affect.
- Executing returns the confirmed lists of services and
  sources and the server resolves again against the model:
  if membership changed since the plan, it blocks with
  `409 update_plan_changed` without downloading anything and
  says what changed. The plan is requested again and the new
  list is confirmed. Executing a blocked plan answers
  `409 update_blocked`.
- A broken, ambiguous or unsupported reference, an invalid
  file or a service with no declared image blocks the whole
  plan: the list would not be reliable.
- The following block only their own service, without
  stopping the rest: a registry service that declares
  `AuthFile=` —the pull through the Podman API does not
  inherit that credential; the way out is to declare an
  `.image` for its image and reference it—, an invalid or
  unloaded `.image` or `.build` source, and a local image
  that is not on disk. If no service can be updated, the
  plan says so and it is not executed.
- podpot's own card, while running, asks for recent
  reauthentication already in the plan, with the warning
  that if the image changed the panel will be cut off for a
  few seconds when it is restarted. After returning from
  reauthenticating, the dialog opens and it is confirmed
  again: nothing is re-executed on its own. Stopped, it
  downloads without coming up and without reauthentication.

## Which route counts

The route comes from the model's resolution, with no second
truth: a reference to an `.image` or a `.build`, by file or
by name matching its resulting image, is that source; the
rest is registry, except a local image with no registry
—`localhost/<nombre>` with no port or a pinned identifier—,
which is not downloaded: what is already on disk is compared
and applied by restarting if it changed. A local registry
with a port, such as `localhost:5000/app`, is downloaded.
The same registry image in two services is downloaded only
once, also when written in two ways that resolve the same.

## Execution as a job

Update is born as an action job with a result per service.
Fixed order: first all the sources in sequence —registry
pull through the Podman API, `.image` and `.build` restarting
their unit over D-Bus—, without stopping at one's failure;
then the restarts. The deadline for each download or build
is 60 minutes; if it expires, the service is stated as
failed without restarting, warning that the unit may
continue in systemd.

The digest is the resolved image identifier before and
after, not the repository digest: a home-built image may
have no registry digest and its identifier does change when
rebuilt. It restarts only if the service was running and the
identifier resolved after the sources differs from the one
its container uses, so an image built earlier with separate
Build is applied with Update. If nothing changed, nothing is
restarted. A stopped card downloads and stays stopped. A
failed pull or build names the service and does not restart
it with a half-finished image; the failure of a shared
source is attributed to each dependent service. If the
digest cannot be checked —Podman layer down, container with
no identifier or ambiguous resolution— it does not restart
blindly and is stated as such. The old image stays on disk
as a recoverable orphan through
[protected cleanup](limpieza-protegida.en.md), and the job's
final line says so.

The units of the referenced `.image` and `.build` files
enter the reader of the card's log hub, so the output of the
download or the build is read in the same stream, mixed with
the pull's progress and the action's output. If a source is
shared, the output is published in the stream of each
affected card and the job is followed from all of them, with
serialisation by card and source keys. Each service is
recorded in the journal with user, card, action and result,
without content or secrets.
