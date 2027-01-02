# Deploying podpot
[Español](despliegue.md)

Installation guide for the complete specified deployment:
a rootless container with its own Quadlet, the whole of
HOME writable and at the same path inside and outside, the
systemd user bus and the Podman socket through the runtime
directory, the journal read-only, the host generator,
`keep-id`, no privileged mode and no host network. It is
the only documented route; compose is not a current route.
Migration from a deployment predating phase 0 remains in
[`docs/migracion-fase-0.md`](migracion-fase-0.md), as a
historical record of its phase.

The release gate is still open: this deployment still has
to be tested on a real machine —that `%h` and `%t` expand
the whole of HOME, that referenced files scattered across
HOME can be edited, that the mounted generator validates
against the real Podman and that the mounted journal can
really be read— before any release. What this guide states
is the settled deployment and its degradations; what only
a real machine can prove is said as such.

## 1. Before copying anything

- Podman 5.2 or later and user systemd, with linger
  enabled so that your user and its systemd exist without
  a session: `loginctl enable-linger`.
- A generic OIDC provider —PocketID or any other— with
  an application for podpot and the exact HTTPS redirect
  registered, with the path `/api/v1/auth/callback`.
- A reverse proxy with TLS in front that preserves the
  public Host: the example publishes the port only on
  `127.0.0.1` and inside the container podpot listens on
  `0.0.0.0:8080`, so full OIDC is mandatory even if you
  publish only on loopback. Publishing on loopback is
  defence in depth, not an excuse to switch off the lock,
  and there is no trust variable that declares the
  publishing safe.

## 2. The risk, stated without softening it

The whole of HOME writable plus the Podman socket is, in
practice, acting as your rootless user: whoever gets into
the panel can edit any referenced file in your HOME,
secrets included, and launch containers as you. The mount
is not the lock; the real boundary is that user plus OIDC
with an allowlist. Everyone allowed can do everything, so
the allowlist is a list of total administrators: short, by
exact `sub` or by group, and email only authorises if your
provider verifies it. No local emergency password: if your
OIDC provider goes down, the panel waits and your services
keep running. The Podman socket must never be exposed
outside the machine.

## 3. Step-by-step installation

Copy the example to your Quadlet root and replace every
example value —issuer, client ID, redirect, allowlist and
hosts—:

```sh
cp examples/podpot.container ~/.config/containers/systemd/podpot.container
```

Create the two Podman secrets without writing them in the
Quadlet or in the shell history; the hyphen reads from
standard input and the session one asks for a minimum of
32 bytes:

```sh
podman secret create podpot-oidc-client-secret -
podman secret create podpot-session-secret -
```

Uncomment in the example the commented mounts that your
machine has: your distribution's generator, the journal
directories that exist and the time zone. The generator
variable is only needed if its path is not one of the
known ones: without declaring it, podpot tries the known
paths by distribution and says which one answers. Reload
and start:

```sh
systemctl --user daemon-reload
systemctl --user start podpot.service
```

Pin a version or a digest of the image in production and
update by hand; `latest` is only the example's starting
point and podpot does not update itself by default. The
image lives in GHCR with tags by version and `latest`,
amd64 only; until the first release after the gate it may
not exist in the registry yet. Registry, versioning,
version button and rollback are in
[`docs/publicacion.en.md`](publicacion.en.md).

## 4. What each line mounts and why

- `Volume=%h:%h` — the whole of HOME writable and at the
  same path inside and outside. The Quadlets in
  `~/.config/containers/systemd`, the referenced files
  scattered across HOME, the editor's prior copies,
  Settings in `~/.config/podpot`, the state in
  `~/.local/state/podpot` and the timer drop-ins live
  there, and paths mean the same on both sides. That is
  why the example no longer carries minimal mounts of
  directories inside HOME: they are unnecessary and they
  showed a deployment that is not the settled one. `%h`
  is the user's HOME according to systemd; if your
  distribution does not expand it that way, replace it
  with your real path, the same inside and outside.
- `Volume=%t:%t` — the whole runtime directory,
  `$XDG_RUNTIME_DIR`: it brings the systemd user bus and
  the rootless Podman socket. `%t` is that directory
  according to systemd.
- `UserNS=keep-id` — essential: without it the mounted
  bus exists but does not answer, because the container's
  uid must match the host's. No privileged mode and no
  host network: do not add them.
- Host generator commented out, read-only and at the same
  path — it is the judge that validates every save with
  `--dryrun`, with the version that will really generate
  the units, and never one packaged in the image. Without
  `PODPOT_QUADLET_GENERATOR`, podpot tries the known
  paths by distribution —the user generator, the system
  one and Podman's `quadlet` binary— and says which one
  answers in the startup dump, in the editor and in the
  deployment zone of the main screen. With the variable
  declared it rules: if it is missing, there is no silent
  fall back to another path and the degradation names the
  exact mount. On startup it is asked for its version
  with no side effects and it is shown next to the Podman
  server version read through the socket; if they differ
  in major or minor, the zone warns, because a newer
  generator can validate keys that the real reload skips
  in silence and the unit disappears, and an older one
  rejects valid keys and blocks saving. If the version
  cannot be read it is said to be unknown, without
  inventing compatibility. If the mounted binary does not
  run inside because of libraries, the editor stays
  read-only with the error and the exact mount: the way
  out is to match the host distribution with the base
  image.
- Journal commented out, read-only and at the same path
  — volatile in `/run/log/journal` and persistent in
  `/var/log/journal`; uncomment the ones that exist. The
  per-card logs come from there, read with the image's
  `journalctl`. Read permission depends on your
  distribution: your user journal is read with `keep-id`;
  the system one may ask for a group.
- `/etc/localtime` commented out read-only — the system
  time zone for the periodic check.
- Podman secrets mounted as files in `/run/secrets`: the
  OIDC secret and the session secret never go in plain
  text in the Quadlet or through the environment outside
  loopback.
- Own identity: podpot's card is seen like any other,
  with status, usage and logs, but Stop, Down and delete
  stay blocked with the reason, Restart and Update warn
  of the cut and ask for recent reauthentication, and its
  Quadlet is edited validated without applying until the
  next restart. It is also recognised without declaring
  it: the own container's identifier —from
  `/run/.containerenv` or from the process cgroup— is
  crossed with the Podman inventory and the unit label,
  and the Quadlet is resolved against the discovered
  files. What is declared with `PODPOT_SELF_UNIT` and
  `PODPOT_SELF_QUADLET` still rules if it is there —the
  example declares it as a way out in odd deployments and
  as a cross-check— and the deployment zone says which
  one rules. If declaration and detection contradict each
  other or detection is ambiguous, the union of candidates
  is protected and the conflict is shown: protecting a
  service too much is an inconvenience, protecting the own
  one too little is stopping the panel from the panel.
  With no signal it is said without guessing by a pretty
  name or by card label, and the way out is to declare
  the two variables.

A reference outside HOME —an `.env` in `/srv`, a
Containerfile in `/mnt`— needs its mount added by hand in
this Quadlet, at the same path inside and outside. The
interface shows the inaccessible reference with the exact
mount that is missing; nothing outside HOME is mounted by
default.

## 5. What degrades if each piece is missing

No capability is faked: each absent mount degrades stated
with its exact remedy, and without a prior copy there is
no saving.

- Without the whole of HOME mounted: settings, state and
  timer time are shown read-only showing the missing
  `Volume=%h:%h` mount, without fabricating an ephemeral
  home inside the container that pretends to persist. The
  Quadlets and referenced files in HOME stay inaccessible
  with their mount shown.
- Without the runtime directory: systemd and Podman are
  shown degraded and stated; the panel serves the model
  with the layers marked, never with invented states.
- Without a reachable generator —no known path mounted,
  the declared one absent or the mounted one not running
  inside because of libraries—: the Quadlet editor stays
  read-only and saving is blocked with the error and the
  exact mount; there is no second validation truth of its
  own. Referenced files are saved, with copy, fingerprint
  and atomicity.
- Without the journal mounted: logs are born degraded and
  stated with the missing mount, without going back to
  another source that duplicates lines.
- Without the time zone mounted: the daily time of the
  periodic check may fall in UTC and the page says so
  showing the applied zone.
- Without full OIDC, allowlist, hosts or secrets by file:
  the process does not start and the error names the
  missing variable, without opening the listener.

## 6. SELinux, with no relabelling by default

The example carries no `:Z` or `:z`: relabelling the
whole of HOME is destructive for the rest of the system
and shared relabelling changes contexts of files that
other services use. On Fedora and derivatives, the context
of HOME and of the sockets can deny access even though the
paths are correct, and the symptom looks like an ordinary
file permission: directories that cannot be written,
degraded logs or a bus that does not answer with
everything mounted.

The diagnosis is checkable in the deployment zone of the
main screen: the mode is read from
`/sys/fs/selinux/enforce` inside the container
—enforcing, permissive, not visible or unknown— and it is
shown with its meaning. That the mode can be read does not
prove there are no denials: in enforcing, faced with the
symptom above with the paths correct, the real denial is
in your distribution's audit journal and it is the first
thing to look at before touching anything.

What way out whoever needs it has, in order: the real
denial from the audit journal first; if there is an
SELinux boolean for the case, that before relabelling; if
relabelling is needed, only the specific directory that
asks for it and accepting the context change, never the
whole of HOME blindly; and if none of that is enough, a
minimal local policy for the specific denial. Do not
disable SELinux or put it in permissive as an installation
step: that switches off the protection of the whole
machine to fix a panel. What no guide can promise is that
a single example works without adjustment everywhere: what
is tested by distribution is said after the real-machine
test of the release gate, and until then what is untested
is said as such.

## 7. Updating and rolling back

Podpot is updated by hand: the *Check podpot version*
button on the updates page asks the registry only when
pressed —with no automatic notice and no telemetry— and
shows the current version, the running digest and whether
there is a new version. Updating is downloading the new
image, pinning its version or digest in the own Quadlet
and restarting the unit knowing the panel is cut; rolling
back is pinning the previous version or digest and
restarting, over SSH if the panel does not answer. The
whole procedure, with what to note down beforehand and
what not to delete until confirmed, is in
[`docs/publicacion.en.md`](publicacion.en.md).
