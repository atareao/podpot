# Protected cleanup
[Español](limpieza-protegida.md)

The cleanup page offers only real orphans, by category and
with an exact list: stopped containers that no unit claims,
unreferenced images, build cache as untagged intermediate
images one by one, networks and volumes that no file
mentions. What a Quadlet references stays out whether it runs
or not, also by raw name, and what any existing container
uses is not offered either. A stopped service's declared
image and a volume's initialization image stay protected.
There is no clean-everything button and no prune: every
confirmed item is a listed item.

## Estimated or unknown space

The plan is requested on demand when opening the page or
refreshing it, with no polling. An image shows the size the
API attributes to it, labelled estimated because shared layers
mean deleting it recovers less than its size promises; the
total sums estimates and is stated as estimated. A volume
shows a size only if the listing gives it without walking its
content; otherwise, unknown, outside the total and counted
separately. Podpot does not walk volumes to measure them and
does not request the API's disk snapshot. Network and stopped
container: space not applicable, with no invented figure.

## When in doubt, protect or block

Without a complete snapshot there is no exact list: a degraded
file, systemd or Podman layer, an unsupported or invalid file,
a key that may reference unmodelled objects, a broken,
ambiguous or conflicting reference, duplicate identities or
unknown use by an existing container block the whole plan,
stated as such, with no half list. A selected stopped
container that uses something protects that something in the
same plan; after deleting it, a second pass will offer it if
it remains an orphan.

`PodmanArgs=` in a `.container` is judged argument by
argument against a closed allowlist of arguments that
limit or behave without naming any object or path, with
the value shape checked: switches such as `--init`,
limits such as `--cpus`, behaviour such as
`--stop-timeout`, and known Linux capabilities. So
`PodmanArgs=--init --cpus=2` does not block. An argument
outside the list, an unknown one, one with a value that
does not fit its shape, or one that cannot be tokenized
without guessing blocks the whole plan naming the
argument: the list is an allowlist, never a blocklist,
because an argument escaping a dangerous list would
reference an object the model cannot see.
`--cap-add=SYS_ADMIN` is shown as a warning without
blocking. `PodmanArgs=` outside `.container`, and
`GlobalArgs=`, `Rootfs=` and `VolumesFrom=`, still block
the whole plan, stated as such.

## Running it

Plan and execution require recent reauthentication. Every
selected volume requires typing its exact name, checked on the
server before creating a job, with a data-loss warning.
Execution re-resolves against the rebuilt model and again when
starting if it waited in the queue: what stopped being an
orphan is not deleted and the partial result says so, without
bringing down the rest. No deletion forces: the stopped
container is removed without its volumes, and if Podman
refuses because something holds the object, its reason is
shown per item. Already absent ends well. The job has no
owning card and its output lives in the job. The plan and
every item remain in latest actions with category, identity
and result, with no content and no secrets; the webhook gains
no cleanup events.

Externals, read-only, leave only through this page. The
previous image and the candidate noted from an update are not
offered while the rollback deadline or the reverted block
remain in force; discarding the rollback or the deadline
expiring releases them —see
`docs/vuelta-atras-manual.en.md`—. With the update state
unreadable, images and cache are not offered, stated as such,
and the rest of the categories carry on.

## Release gate

Cleanup is not taken as good in production until it is tested
on Lorenzo's machine without touching what is referenced in
his home: the exact shape of mounts, networks, parent and
sizes in his Podman, the refusal to delete what is held in his
version, and lightness measured there. The release gate
remains open.
