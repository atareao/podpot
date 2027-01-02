# Governed auto-update timer
[Español](temporizador-autoactualizacion.md)

Status: done in PR 3 of phase 5, with the
manual check without downloading and the dry-run one done
in PR 4 and updating from the list with periodic
checking in PR 5, manual rollback in PR 6
—the native timer does not obey its block, stated in
the detail and in the plan— and automatic rollback in PR 7, with
phase 5 closed in `development` on merging its
closure. The release gate remains
open without exception: none of this authorizes merging
to `main` or publishing a release until testing the example
on Lorenzo's machine —timer against his
real systemd included—, measuring real lightness there and
obtaining his express approval.

podpot governs Podman's native timer without
reinventing it. The *Updates* page shows the
state of `podman-auto-update.timer` and of its service
just as the systemd user manager declares them:
existence, file state, active and
substate, calendar, next and last firing,
fragment and drop-ins. The names are fixed in the
code: no client can name another unit through
this route and it does not go through the Quadlets guard, because
this unit is not a Quadlet.

## Activating and stopping

Activating is persistently enabling and starting the
timer; stopping is stopping and disabling it. Both
ask for recent reauthentication and confirmation that
states what is scheduled: Podman will update only the
containers with an active policy and will restart those that
change image. An active policy with the
timer stopped, absent or degraded is warned about on
the card, on the service and on the page; with the
timer active no false warning is given.

Masked, static, generated, linked or absent
is shown degraded with the exact manual remedy.
podpot does not create package units or unmask
anything: if your distribution does not ship the timer, it
states so and the panel keeps working.

## The time, with its own drop-in

Changing the daily time writes its own drop-in
`~/.config/systemd/user/podman-auto-update.timer.d/50-podpot.conf`
with empty `OnCalendar=` first —the reset that erases
the package calendar— and the new daily value
afterwards. The write is atomic, with a prior copy and
fingerprint; afterwards there is a systemd reload, a restart of the
timer if it was active and verification that
systemd declares the new calendar and a next
firing before stating it done. If the verification does not
match, it is stated and done is not faked.

Foreign drop-ins or its own one touched by hand block,
stated, with the list shown: the way out is editing the
time by hand in those drop-ins or removing the foreign one and
returning. Removing its own time deletes only that drop-in,
with its prior copy, and returns to the package schedule.
The truth of the schedule is systemd; *Settings* does not keep
a second time.

The drop-ins directory lives inside HOME and the full
deployment mounts the whole HOME —`Volume=%h:%h`,
see [`docs/despliegue.en.md`](despliegue.en.md)—, with no mount of
its own. With no reachable HOME the time is shown read-
only with the exact mount that is missing. Activating, stopping
and launching the immediate one go through D-Bus and do not need that
mount.

## The immediate one

*Update now* starts the native service as a
job waiting for its job: it is asking Podman for what is
its own, with its native rollback. The detail per
container comes from the model, the journal and the next
snapshot, not from an output that D-Bus does not give. If the service
of your distribution includes image pruning after
updating and it can be read from its command, the
confirmation shows it before launching; if the
command was read whole and it does not prune, that is also stated; if it
cannot be read, unknown is stated. It is never
deduced from the distribution.

The dry-run check lives on the page with the
PR 4 engine, scoped to effective policies; see
[`docs/comprobacion-actualizaciones.en.md`](comprobacion-actualizaciones.en.md).
Neither the timer nor the dry-run one update
selected items, check periodically or roll
back on their own: that remains in its PR.

## Logging

Activating, stopping, changing or removing the time and launching the
immediate one stay in recent actions with plain
labels, actor, target and result, without file
content or secrets. The new time is logged:
it is the data that the change declares.
