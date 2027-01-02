# Manual rollback

[Español](vuelta-atras-manual.md)

Status: done in PR 6 of phase 5, merged in
#117, with the automatic rollback in PR 7
—see `docs/vuelta-atras-automatica.en.md`— and phase 5
closed in `development` when its closure was merged. The
release gate remains open without exception:
none of this authorises merging into `main` or publishing a
release until the example is tested on Lorenzo's machine
—rollback and discard against his real Podman, cleanup
without offering the protected previous one and lightness measured there—
and his express approval is obtained.

When podpot updates a service —card Update,
global update or download from the detail of an
`.image`— it records before downloading the previous image and
the candidate in the persistent state. The service
detail shows the rollback state and offers the
*Roll back* button while the previous one is still on disk and
within the Settings deadline —7 days by default—. If the
previous one is no longer there, the deadline expired or the state could
not be read, the button is disabled with the reason written out.

## Rolling back

- Exact plan before touching anything: all the services
  that share the effective reference, warnings and
  blocks. Plan and execution ask for recent
  reauthentication.
- Executing retags the recorded previous image with the
  declared effective reference through the Podman API, without
  editing the Quadlet. The effective reference is the source's
  —registry or local, or the resulting one of an
  `.image` or a `.build`—, not the resource file
  name. A reference pinned by digest blocks,
  stated as such: retagging would not change what the Quadlet
  resolves.
- Afterwards the update is recorded as reverted and only
  what was running is restarted, in sequence, with a
  result per service. If retagging fails, nothing is
  recorded as reverted and nothing is restarted. If a restart
  fails, the badge stays and the partial is stated.
- A stopped service is retagged and stays marked
  pending start, without starting it.
- Podpot's own can roll back from its detail,
  with a cut-off warning; if it only enters by sharing the
  reference with another service, the plan blocks, stated as such.

## Shared image

Retagging touches the common image store: the plan
lists all the services that share the effective
reference and blocks if any does not enter —with no record,
with a different previous one or candidate, with the declared
image changed since the record, blocked in the
model or already reverted in another state—. A record is not
chosen blindly.

## Blocked candidate and reverted badge

On rolling back, the candidate stays recorded by
identifier and digest and blocked during the Settings
deadline. The card and the detail show the
*Update reverted* badge.

- The check without downloading does not mark the
  blocked candidate as available: it states it as reverted, with the way out of
  discarding the rollback or waiting for the deadline, and with no
  available webhook notice.
- The global update excludes it or blocks it, stated as such,
  with the candidate named; it is not retried silently.
- The manual card Update and the download from the
  detail of an `.image` warn about the block with the
  candidate named and ask for exact express confirmation
  in the confirmed plan; without it they block without downloading.
- Podman's native timer does not obey podpot's block:
  if the effective policy is still active, the
  detail and the plan warn about it with the way out of removing the
  policy or stopping the timer. Podpot stops nothing
  silently.

## Discarding and expiring

Discarding the rollback —from the detail, with an exact
plan and recent reauthentication— clears previous one,
candidate, reverted badge and block, and releases the
protection in cleanup. If the candidate is still on disk,
it is retagged as declared before clearing the
record, without restarting anything; if it is no longer there, it is stated and
discarded just the same. If retagging the candidate fails, nothing
is discarded.

Once the deadline passes without discarding, the rollback expires:
it is no longer offered and the previous one and the candidate become
orphans offerable in cleanup again if nothing else
protects them. Changing the deadline in Settings moves the expiry
of what is not reverted; a block already placed on reverting is not
rewritten.

## Cleanup

While the record protects —deadline not expired or
reverted block in force— the previous image and the
candidate are not offered in cleanup. If the update
state is unreadable, cleanup offers neither images
nor cache and says so, leaving the rest of the categories.

## Log

The rollback and the discard are logged per service
with actor, target and result, with no content or
secrets. The job output is mixed into the log stream
of each affected card. There is no webhook notice
for the manual rollback: whoever asks for it is right there.
