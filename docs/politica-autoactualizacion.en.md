# Auto-update policy
[Español](politica-autoactualizacion.md)

Status: done in PR 2 of phase 5, with the
governed native timer and the updates
page done in PR 3 and the manual check
without downloading in PR 4 and updating from the
list with periodic checking in PR 5, manual rollback
in PR 6 and automatic rollback in PR 7, with
phase 5 closed in `development` on merging its
closure. The release gate remains
open without exception: none of this authorizes merging to
`main` or publishing a release until testing the example on
Lorenzo's machine —policy changed against his
real Podman and effective label after recreating included—,
measuring real lightness there and obtaining his express
approval.

podpot governs Podman's native auto-update without
reinventing it: the policy lives in the Quadlet as
`AutoUpdate=registry` or `AutoUpdate=local`, and whoever
downloads and recreates is Podman with its timer. The
manual card Update keeps existing as it was.

## Declared versus effective

Each service shows two truths:

- *Declared*: what the Quadlet says, normalized to
  no auto-update, `registry`, `local` or not
  supported. The historical `image` alias declared by
  hand is shown as not supported: it can be replaced or
  removed from the panel.
- *Effective*: what the `io.containers.autoupdate` label
  of the real container says, with
  the historical alias read as `registry`. With no
  container it is unknown and is stated as unknown.

When they disagree, the *pending application* mark lives
until the container is recreated, because the label is only
born on recreating it. A card that mixes policies per
service is stated as *mixed*, with its active and
pending ones counted. An active policy with the
timer stopped, absent or degraded carries the
real warning of its state, with the way out of the
*Updates* page; with the timer active no false
warning is given. See
`docs/temporizador-autoactualizacion.en.md`.

## The switch

The *Policy* button on card and service opens a
three-state selector and asks for the exact plan before
confirming: files that would be touched with their source
policy, blocks with reason and way out, and warnings.
Confirming rewrites only the `AutoUpdate=` line inside
`[Container]`, leaving the rest of the file byte by
byte: it replaces preserving indentation, inserts after
`Image=` if missing and removes the line when moving to no
policy. The whole set is validated with the
generator in one pass, a prior copy of
each changing file is kept before writing any, the
write is atomic and there is a single systemd
reload. Nothing is restarted or downloaded.

The following block, stated, without writing anything:

- Duplicated `AutoUpdate=` —also with the same
  value—, continued with a backslash, outside `[Container]`
  or with no `[Container]` section.
- With no reachable generator: without a generator no
  Quadlet is saved, it fails closed.
- For `registry`: with no declared image, short
  unqualified name, image pinned by digest, local
  image or resolved by a `.image` or `.build` resource.
  Each block states its way out: qualify the name,
  declare the resource or use `local` if there is a local step.
- Invalid file or service blocked on the card.

`local` on a registry source with no local step
warns without blocking: the policy is written and the warning
says there will be nothing local to pick up.

The switch is strict: if the plan changed since
it was shown —fingerprints or card membership— none
is written and a new plan is requested. A write failure
halfway restores what was written and the partial is
stated per file with its copies.

## The default policy

The default policy lives in *Settings*, kept in
HOME and editable by the user. It rules in the
template of each new service: the editor shows it
before saving and it can be edited or removed in the
text. If Settings does not answer when creating, it is stated and the
template is born without a policy, without faking the default.

Saving the default does not rewrite any existing
Quadlet. Applying it to existing ones goes through a separate
button in *Settings*, with the exact list of files
that would be touched, stated exclusions —the own one
always, the invalid and what is blocked by reference—,
confirmation and recent reauthentication in plan and
execution. Only what was confirmed is touched: what changed
since the plan fails stated per item and the rest is
applied, with the partial shown per file. The button
applies the saved default, not an unsaved
draft: if the draft differs, the button is
disabled stating so.

## podpot's own

podpot does not auto-update by default and does not activate
the policy on itself from the panel: the selector
disables it with the reason written. If it is given
`AutoUpdate=registry` by hand in its Quadlet, the protected
card shows it with a cut warning —updating it
cuts the panel— and removing it from the panel is
allowed, with recent reauthentication. Applying the
default to existing ones always excludes it, stated in the
list. Activating a card that contains the own one
blocks entirely if that would change the declared policy of the
own one: it is removed or activated per service.

## Logging

Each plan and each change stay in the action
log and in recent actions with a plain label,
actor, target with the destination policy and result
`ok`, `partial` or `error`, without file content.
