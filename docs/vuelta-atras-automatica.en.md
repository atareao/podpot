# Automatic rollback

[Español](vuelta-atras-automatica.md)

Status: done in PR 7 of phase 5, merged in
#118, with phase 5 closed in `development` when
its closure was merged. The release gate remains open without
exception: none of this authorises merging into `main` or
publishing a release until the example is tested on Lorenzo's
machine —automatic rollback against his real Podman, the real
shape of the restart counter, health and the start
period in his compat API, detection of the native
timer, rollback webhook against his real receiver and
lightness measured with watching in window— and his
express approval is obtained.

If the new image breaks the service within the window,
podpot rolls back on its own and notifies. The window is ruled from
Settings: 10 minutes by default, between 1 and 60, from when
the new container starts. Changing it does not rewrite
open windows.

## When observation is armed

- Updates launched by podpot —card Update,
  global update and a detail that applies by restarting—:
  it is armed when the service that was running is restarted with a
  changed image, or when that restart fails with the
  candidate already downloaded. Downloading without applying and what is
  stopped do not open a window: the new container has not
  started yet.
- Native timer, in what is observable: if podpot
  knew the previous image and the container moves to another
  image with an active effective policy, it is armed with native
  origin and the one that was running rotates to previous. With no saved
  previous one it is not armed nor invented, and the detail says so.
- The observation lives in the persistent state and
  survives restarting podpot within the window; on
  return it is resumed, and expired it is closed, stated as such. With podpot
  down, control is not faked.

## What counts as failure

- The unit moves to failed.
- The container exits and systemd restarts it two or more
  times within the window, by restart counter
  from the baseline taken when arming.
- The healthcheck moves to *unhealthy* after its declared
  start period.

With no signal there is no rollback: a slow service with no
healthcheck and no ready notification is not declared
broken for taking long. Active when the window closes is success, and
the window is closed, stated as such, with no signal. The manual
rollback stays available during the deadline.

Stopping or restarting by hand during the window —card,
detail or Down— cancels the observation before acting,
stated in the detail and in the log. The manual rollback and
the discard also close it: the automatic one re-resolves
when executing and does not duplicate if they arrived first.

## Bounded watching

Watching sleeps with no window: it is woken by the
notices of the systemd watcher, the arming of an
observation and a timer until the next closure or
the next bounded reading only while a window is
open. Readings are only of the observed
containers, through a separate inspection port: with no
polling of the whole model and no collector awake. Outside a
window, zero polling cost.

## On rolling back

The same mechanism as the manual rollback, without a second
one that could diverge: retagging the previous one without touching the
Quadlet, restarting what was running, reverted badge with a
block on the candidate during the deadline and shared ones
included or a whole block, stated as such. With no reauthentication
—there is no person— and with actor *podpot* in job and
log. If the plan blocks when executing, the observation
is closed blocked with the reason in the detail and in the
log, without retagging halfway.

The webhook notifies the rollback once per reverted
service, event `update_rolled_back`, with exact
keys: card, service, unit, signal, declared
image, candidate digest if known and time.
With no logs, content, secrets or the URL. Same deadline and
one retry as the rest of the events.

The update job summary states the open
observation: success is not closed until the
window passes with no signal. The card shows the *Under
observation* badge and the detail the complete state: in window
until when, cancelled by hand or automatic reverted
with its signal.
