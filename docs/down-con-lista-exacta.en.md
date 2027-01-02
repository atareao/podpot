# Down with an exact list

[Español](down-con-lista-exacta.md)

Down brings a whole card down as in dockrs: it stops its
containers and removes the network that only it uses. Stopping
the unit already deletes the container, but the network
survives unless `NetworkDeleteOnStop=true`; that is what Down
adds to Stop. It never deletes volumes, images or Quadlet
files.

## Plan and confirmation

- The **Down** button lives on the card and on its detail
  page. When it is opened, the exact plan is requested from
  the server and shown as it is before acting: services that
  will be stopped and those already stopped, networks that
  will be removed, networks that are spared with their reason
  and who they are shared with, and volumes, images and files
  that are kept.
- Executing returns the confirmed lists and the server
  resolves again against the model: if membership changed
  since the plan, it blocks with `409 down_plan_changed`
  without executing anything and says what changed. The plan
  is requested again and the new list is confirmed.
- Plan and execution always ask for recent reauthentication,
  the plan too: it is the prelude to removing a network.
  After returning from reauthenticating, nothing is
  re-executed on its own; the dialog opens and it is
  confirmed again.
- podpot's own card does not offer an executable Down and the
  reason can be read on the button, as with Stop and delete.

## Which network is removed and which is spared

Only the network declared with `Network=` that resolves to a
discovered `.network` resource and that no other card or
resource references is removed. The following are spared,
listed with their reason:

- the one shared with another card, saying who with;
- the external one with no file, even if only this card uses
  it;
- the system or default one —`host`, `none`, `private`,
  `bridge`, `slirp4netns`, `pasta`—;
- the one reached only through a unit dependency;
- the one belonging to a resource with a name conflict or an
  invalid file, because removing it could take the wrong one.

The removed network comes back on its own when the card
starts: its file was not touched and systemd recreates it.
Down is not deleting the definition.

## Layered execution

Down is born as an action job in a fixed order: first it
stops the containers with a result per service —the one
already stopped is not acted on and is said to be so— and
only with all of them stopped does it remove the networks,
one by one and without forcing, through Podman's deletion
port. If a service does not stop, no network is removed and
the partial result lists what stayed alive. If Podman refuses
because something outside it holds on to the network, that
item ends in error with the reason and the outcome states
the partial result by layers. The output is mixed into the
card's logs and each layer is recorded in the journal with
user, card, action and result, without content or secrets.

## API

- `POST /api/v1/model/cards/{id}/down/plan` — the exact plan
  without touching anything.
- `POST /api/v1/model/cards/{id}/down` — executes the
  confirmed lists and answers `202` with the job; blocks with
  `409 down_blocked` or `down_plan_changed`, podpot's own
  with `protected_unit` and an unknown card with `404`.
