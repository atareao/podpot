# Separate Build

[Español](build-separado.md)

Build builds the images of the `.build` files referenced by
a card, as in dockrs, and does not restart any container.
The new image waits for its next restart: whoever wants to
apply it uses Update or Restart if they already know it
changed; see [`update-manual.en.md`](update-manual.en.md).
The detail page of a `.build` builds through the same route,
with a single item.

## Plan and confirmation

- The **Build** button lives on the card and on its detail
  page. With no referenced `.build` it appears disabled with
  the reason written next to it: there is no image to build.
- When it is opened, the lightweight plan is requested from
  the server and shown as it is before acting: `.build` files
  to build, deduplicated —two services sharing the same one
  build it only once—, their unit, the resulting image if it
  is known, whether it is shared and with which other cards,
  and the services that will use the new image at their next
  restart.
- Executing returns the confirmed list and the server
  resolves again against the model: if membership changed
  since the plan, it blocks with `409 build_plan_changed`
  without building anything and says what changed. The plan
  is requested again and the new list is confirmed.
- An invalid `.build`, one with a name conflict, with the
  systemd layer down or with the unit not loaded blocks the
  whole plan with its reason, and so does a broken or
  ambiguous reference in a service of the card: the list
  would not be reliable. Executing a blocked plan answers
  `409 build_blocked`.
- Without reauthentication: building does not remove or
  restart anything that is running. podpot's own card can
  build, with the warning that the new image will affect
  podpot at its next restart.

## Which reference counts

Every `.build` that the model resolves as a resource
referenced by the card counts: by file, with
`Image=app.build`, and by image name matching its
`ImageTag=`. It is the same resolution that feeds the card's
resources, with no second truth.

## Execution as a job

Build is born as an action job: each `.build` restarts its
unit over D-Bus in sequence —restarting covers the stopped
or finished unit, and starting one that is already active
would rebuild nothing— with a result per item. A failed
build is stated with its unit and its output in sight, and
does not stop the others; the outcome states the partial
result.

The wait deadline for each build is 60 minutes, not the
job's ordinary 60 seconds. If it expires, the item ends in
error warning that the build may continue in systemd and
that its output can be read in the stream: neither a feigned
failure nor a feigned success. The unit's own
`TimeoutStartSec` takes precedence over that deadline.

The unit of the referenced `.build` enters the reader of the
card's log hub, so the journal output of the build is read
in the same stream, mixed with the action's output. If the
`.build` is shared, the output is published in the stream of
each affected card and the job is followed from all of them.
With a filter for a specific service, the build lines stay
out except the action lines, which remain visible.

Each item is recorded in the journal with user, card, action
and result, without content or secrets. The job's final line
says that no container was restarted and that applying the
new image is Update or Restart. Building does not touch
files: it neither creates nor clears pending-change marks.
