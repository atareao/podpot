# Global update and periodic check

[Español](actualizacion-global-periodica.md)

Status: done in PR 5 of phase 5, with the manual
rollback in PR 6 —see
`docs/vuelta-atras-manual.en.md`— and the automatic one in
PR 7 —see `docs/vuelta-atras-automatica.en.md`—, with
phase 5 closed in `development` when its closure was merged.
The release gate remains open without exception:
none of this authorises merging into `main` or publishing a
release until the example is tested on Lorenzo's
machine —global update and rollback against his
real Podman, checking against his registries,
available webhook against his receiver and lightness
measured there at rest, watching, with the periodic check armed
and during a check included— and his
express approval is obtained.

The *Updates* page acts from the check
list: checkboxes to select services from
several cards and an *Update everything available* button.
Everything available means everything available in the confirmed
plan, not every service blindly.

## Exact plan and execution

- The plan shows services, sources deduplicated across
  cards, cards affected by a shared source
  and excluded ones with a reason.
- Executing returns the confirmed lists of services,
  sources and excluded ones; the server re-resolves against the
  model and, if anything changed, blocks without downloading.
- Podpot's own only enters when expressly selected, with
  a cut-off warning if it is running and recent reauthentication.
  An everything never drags it in: it stays excluded, stated as such.
- Updating selected ones without podpot's own does not ask for
  reauthentication. Neither does the manual check.
- What is stopped stays stopped: it downloads or builds without
  starting it. Only what was running and changed
  image is restarted.
- Reverted ones with a current block, not checkable ones and ones
  blocked by `AuthFile=` stay excluded or
  blocked, stated as such, without stopping the rest.
- The final summary is per service: unchanged,
  updated and restarted, downloaded without restarting because
  stopped, blocked or failed. A partial is not sold
  as a closed success.

## Previous image saved

Before downloading or restarting, podpot records in the
persistent state the previous image and the candidate of
each updated service, also in a card Update and
in the detail of an `.image`. The page shows it as
*previous image saved*.

Protection in cleanup was brought forward to this PR: the
recorded previous image and candidate are not offered
in cleanup while the deadline or the reverted block
holds. If the update state is unreadable,
cleanup offers neither images nor cache and says so, leaving
the rest of the categories. The rollback button lives
in the service detail since PR 6.

Without writable state there is no download: the plan blocks,
stated with the missing mount, because downloading without
recording the previous one would break the rollback promise.

## Periodic check

Settings rules frequency and time without restarting:
off, hourly, every 6 hours, daily or weekly on
Monday, by default daily at 04:00 in the system
time zone. A single task sleeps until the
next due time calculated from Settings and the last
persisted check, with no short polling; changing
Settings wakes it and recalculates.

If podpot was down and the check fell due, on
start there is a single recovery one with a short wait
and jitter, not a burst per missed period. A
nonexistent time due to a clock change runs at the
first valid time after it; a repeated one, at its
second occurrence.

If the native timer is active and its next
firing falls on the same night —local window from 18:00
to 12:00— as the due check, the services with an
effective policy are excluded from that check and it is
recorded as *skipped due to native timer*; those without a
policy are checked just the same. The manual check
is never excluded.

The Quadlet example carries the read-only mount of
`/etc/localtime` commented out; without it the applied zone
may be UTC and the page shows it just as it is. It is not the
complete phase 6 deployment.

The available badge expires when a check finds it up to date, when it is
updated or when the declared image changes. The page
shows last, next, time zone and skipped ones.

## Available webhook and log

If enabled in Settings, the webhook notifies once per
new digest, not on every check, with exact keys for
event, card, service, unit, declared
image, remote digest and time; with no logs, content or
secrets. The dry-run check does not notify.

The periodic one is logged with actor `podpot` and one
summary line, with no line per up-to-date service. The
global update is logged with actor, service and
result.
