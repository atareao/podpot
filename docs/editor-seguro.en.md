# Safe editor: generator and prior copies
[Español](editor-seguro.md)

Status: complete safe editor and layered lifecycle, with
phase 2 closed in `development`. The editor's deferred
route edits the whole text, creation by the three paths
ends in it with a template, and there is no write route
through modelled fields left: creating, editing, moving,
renaming and deleting go through the safe pipeline and its
exact plans.

## What saving does

- Validates the candidate with the Quadlet generator in
  `--dryrun`, in context: the root's Quadlets and the
  candidate replaced or added, pointing the generator at
  that temporary directory with `QUADLET_UNIT_DIRS`. If
  the generator rejects it, the file stays intact and its
  output is shown trimmed to whoever saves.
- Compares the content fingerprint against disk just
  before writing. If the file changed since it was opened,
  saving is blocked showing the current content: someone
  else's change is not stepped on in silence.
- Copies the previous version outside the discovered root,
  with a manifest —original path, date, fingerprint and
  who saved—, closed permissions and retention of 20
  copies per file and 90 days.
- Writes atomically keeping the permissions, asks for
  `daemon-reload` and does not restart anything. The model
  marks the change pending application until what is
  running starts after the save, with the affected cards
  if the file is a shared resource.
- Restoring a copy goes through the same path: conflict,
  validation, copy of what is replaced, atomic and reload.
- Editable content is capped at 1 MiB.

## Referenced files

Any referenced path the process has access to is editable,
secrets and credentials included, with no HOME fence. The
identity is not a free path from the client: it is the
entity that declares it plus the declared key and value,
and the server resolves it against the model's references.
What is not declared is not opened even if it exists: the
editor is not an arbitrary file reader.

- Opening also asks for recent reauthentication, because
  it shows the content. Listing copies, saving and
  restoring, likewise.
- Saving carries a prior copy, fingerprint, blocking
  conflict and atomic write, but it does not validate with
  the generator or reload systemd: with no reachable
  generator referenced files keep being saved. It stays
  pending application on the affected cards.
- A symbolic link is edited at its target and it is said:
  the real path is shown, it is saved over the target with
  its permissions and the link stays a link.
- Resolution expands `%h`, `%%`, `~` and relative paths
  against the root. A specifier that is not known how to
  expand is shown inaccessible with its reason, without
  inventing a mount.
- If the file does not exist but its parent directory
  does, it is a broken reference and is not created in
  silence. If not even the parent exists, from inside an
  absent mount cannot be told apart from an absent tree:
  it is shown inaccessible with the exact mount that
  resolves it, in the form `Volume=<padre>:<padre>:rw`. A
  referenced directory is a valid mount, not a broken
  reference, and is not edited as text.
- If the real path is a discovered Quadlet, it is not
  edited through the referenced route: it links to its
  Quadlet editor, with validation and reload.
- The content never goes to the journal or to the URL. The
  record says which file and which cards, never what it
  carried inside.

## Moving and renaming by label

Moving a service to another card, to a new one by name or
to its own card by removing the label, and renaming a
whole card, rewrites only the `Label=podpot.stack=...`
line inside `[Container]` of each affected file. The rest
stays byte for byte: comments, order, unknown keys and
line endings. Renaming files and units is not done through
this route.

- Before confirming the exact plan is shown: files that
  are touched with their fingerprint, origin, destination
  and whether the destination already exists and the
  services join it. They never join in silence. Executing
  requires that membership and those fingerprints; if a
  file changed, none is written and the one that entered
  into conflict is named.
- Validation is of the whole set in a single context with
  all the candidates replaced. With no reachable
  generator, executing is blocked like every Quadlet save.
- Each file is copied beforehand, all are written
  atomically and a single reload is asked for, without
  restarting any container. What is running stays pending
  application. If writing fails halfway, what was written
  is restored and the partial result is said with its
  list.
- What is ambiguous is blocked with a reason and is fixed
  in the editor: a repeated label with different values or
  with no value, a continued line or one shared with other
  keys, or an invalid destination name. Podpot's own card
  is not moved or renamed and does not receive joins.

## What to mount

The example `examples/podpot.container` is the complete
deployment —the whole of HOME at the same path, see
[`docs/despliegue.en.md`](despliegue.en.md)— and it
carries commented out:

- The host generator read-only and at the same path, with
  `PODPOT_QUADLET_GENERATOR` declaring that path. The path
  depends on the distribution: the user generator
  (`podman-user-generator`), the system one with `--user`,
  or Podman's `quadlet` binary. Without the variable,
  podpot looks for those known paths in the visible file
  system.
- The prior copies directory inside HOME, with
  `PODPOT_BACKUP_DIR` declaring its path; with the whole
  of HOME it needs no mount of its own. Without the
  variable it hangs off the user state:
  `$XDG_STATE_HOME/podpot/backups` or
  `~/.local/state/podpot/backups`. Always outside the
  discovered root.

The own identity is also recognised without declaring it:
the own container crossed with the Podman inventory gives
the unit and the Quadlet, what is declared rules if it is
there and in contradiction or ambiguity the union is
protected with the conflict shown in the deployment zone.
See [`docs/despliegue.en.md`](despliegue.en.md).

## With no reachable generator

With no generator no Quadlet is saved; referenced files
are, because their safety net is copy, conflict and
atomicity. Opening content, listing copies and the rest of
the panel work the same; saving, creating through the
pipeline and restoring are blocked with the reason and the
declared path or the paths searched, without touching
disk. There is no degraded route of saving without
validating: the generator is the only judge of whether a
candidate is a valid Quadlet, and a second truth of its own
would fall out of sync when Podman evolves.

With no resolvable or writable copies directory the same
happens: without a prior copy there is no saving.

## The content API

- `GET /api/v1/editor/quadlets/{file}/content`: text,
  fingerprint, copies and generator status.
- `PUT /api/v1/editor/quadlets/{file}/content`: content
  and base fingerprint. Saving is sensitive:
  reauthentication if the last one was more than 15
  minutes ago. The own Quadlet is edited validated without
  applying until the restart.
- `GET /api/v1/editor/quadlets/{file}/backups`: the prior
  copies.
- `POST /api/v1/editor/quadlets/{file}/restore`: copy by
  opaque identifier and base fingerprint, also sensitive.
- `GET /api/v1/editor/references/{entity}/content?key=…&value=…`:
  opens the referenced file declared by that entity with
  that key and that value. Sensitive also on opening.
- `PUT /api/v1/editor/references/{entity}/content`: key,
  value, content and base fingerprint. With no generator
  or reload.
- `GET /api/v1/editor/references/{entity}/backups?key=…&value=…` and
  `POST /api/v1/editor/references/{entity}/restore`:
  copies and restoration of the referenced file, sensitive
  likewise.
- `POST /api/v1/editor/services/{file}/move/plan` and
  `POST /api/v1/editor/services/{file}/move`: exact plan
  and execution of moving a service between cards by
  label.
- `POST /api/v1/editor/cards/{id}/rename/plan` and
  `POST /api/v1/editor/cards/{id}/rename`: exact plan and
  execution of renaming the whole card by label. Plan and
  execution are sensitive just like saving.

Outcomes that need detail carry it in `details` inside the
error envelope: current content and fingerprint in
conflict (`content_conflict`), generator output when it
does not validate (`generator_rejected`), paths searched
with no generator (`generator_unavailable`), copy and
fingerprint when the reload fails with the file already
saved (`reload_failed_after_save`) and size and limit when
the content does not fit (`content_too_large`). The edited
content and the generator output never go to the journal.
An undeclared referenced file answers
`reference_not_found` without reading anything; a declared
but not editable one, `reference_not_editable` with
reason, resolved path and missing mount if applicable.

## Layered deletion

Deleting distinguishes file, unit and real resource, with
an exact plan before confirming and a whole preflight: if
something blocks —a referenced resource, the protected own
card, a fingerprint changed since the plan, an impossible
prior copy or a down systemd layer with something to
stop— nothing is executed and what and why is said.

- Service and card: they stop their running containers
  with the existing Stop, delete only their `.container`
  files, do a single reload and keep volumes, networks and
  images, listed as kept with their shared ones. If a Stop
  fails no file is deleted and the partial result is said
  to be partial.
- Referenced resource: blocked, saying which services and
  cards use it, including references by raw name. First
  the reference is removed by editing; then it is deleted.
- Free resource: by default only the file is deleted.
  Deleting the real object as well requires a separate
  checkbox that is born unchecked; the real volume also
  requires writing its exact name, checked on the server
  too. With no forced deletion: if Podman refuses, the
  result says it by layers —file out, object still
  present— without faking success.
- Every deleted file leaves a prior copy of bytes just as
  they are in the copies directory, with a manifest and
  the same retention; also if it is not UTF-8 or exceeds
  1 MiB, up to a fence of 64 MiB above which deletion is
  blocked and the file is removed by hand. With no usable
  copies directory nothing is deleted.
- Down is not this: deletion uses Stop as an internal step
  and does not remove networks. Orphan cleanup lives on
  its page protected by references, see
  [`limpieza-protegida.en.md`](limpieza-protegida.en.md).
- Routes: `POST /api/v1/editor/cards/{id}/delete/plan` and
  `POST /api/v1/editor/cards/{id}/delete` for the card;
  `POST /api/v1/editor/entities/{file}/delete/plan` and
  `POST /api/v1/editor/entities/{file}/delete` for service
  and resource. Plan and execution are sensitive:
  reauthentication if the last one was more than 15
  minutes ago. The old `DELETE /api/v1/quadlets/{name}` no
  longer exists.
