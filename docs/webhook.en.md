# Webhook for failed, recovery, available and rollback
[Español](webhook.md)

Status: done in phase 3 PR 7, moved to Settings
in phase 5 PR 1 and with an update-available
notice once per new digest since PR 5, only
if enabled in Settings —see
`docs/actualizacion-global-periodica.en.md`—, and with an
automatic-rollback notice since PR 7 —see
`docs/vuelta-atras-automatica.en.md`—.

Podpot can notify a URL of yours when a governed service
goes to failed and when it recovers. The receiver
can be Matrix, ntfy or whatever you already have: podpot makes a
JSON POST and knows nothing more about it. With no URL configured,
no call goes out: zero telemetry, like everything else.

## Configuration

The URL lives in Settings, on the panel page, and takes
effect on saving without restarting. Empty turns the webhook off. It has
to be an http or https URL with a host; changing it requires
recent reauthentication.

`PODPOT_WEBHOOK_URL` in the Quadlet remains as a legacy
seed: if Settings declares a URL or an express off, the
variable is overridden; if Settings says nothing, the
variable rules and its origin is shown as inherited. The first
save from Settings writes a value or an off and the
variable stops ruling. Declared empty or invalid, it is still
a startup error that names the variable without
publishing its value, because the URL may carry a credential
in the path or the query. The startup dump only
says whether there is a seed, never the URL, and the action
log does not carry it either. See `docs/ajustes.en.md`.

## What it reports and what it does not

- A governed unit —a `.container` discovered at the
  root— that goes to `failed` notifies once, and its exit from
  `failed` notifies once as a recovery.
- Starting podpot with a unit already failed does not notify: the
  initial snapshot is seeded in silence. Its recovery will
  notify. Restarting podpot reseeds, so what failed
  while podpot was down does not notify on return: that is the price of not
  alerting on the initial state. Turning the webhook on from
  Settings seeds the same way, without notifying about what has already failed, and
  turning it off releases the snapshot and stops comparing.
- A routine restart does not notify: only the
  transitions that enter or leave `failed` count.
- A failed `.build` or `.image` resource does not notify through here:
  its outcome already remains in the job that actioned it.
- A unit in a failure loop notifies on every real transition.
  There is no invented silencing: if the loop floods you, the fix is the unit, not the notice.
- If the systemd layer does not respond, the unknown state does not
  fabricate transitions: the previous snapshot is kept and the
  real transition is compared when the layer returns.
- It notifies of an available update once per new
  digest, only if enabled in Settings, and of an automatic
  rollback once per reverted service, with its
  signal.

Detection does not poll: it compares the model snapshot
on each notice from the systemd watcher, the same one that
refreshes the panel. With no URL nothing is compared and that
cost is not paid.

## The payload

Exactly these keys, with no logs, content or secrets:

```json
{
  "event": "unit_failed",
  "card_id": "label:web",
  "card_name": "web",
  "service": "web.container",
  "unit": "web.service",
  "previous_state": "active",
  "new_state": "failed",
  "timestamp_ms": 1767000000000
}
```

`event` is `unit_failed`, `unit_recovered`,
`update_available` or `update_rolled_back`. Available
carries the declared image and the new digest instead of states;
rollback carries the signal, the declared image and the
candidate digest if known. `timestamp_ms` is the notice
time in milliseconds since the epoch.

## Delivery and log

Each notice is sent with a 5-second deadline per attempt
and at most one retry, after a short pause, on
network failure or an error response from the receiver. The second
failure is logged and that is it: no loop and no blocking the
panel, because sending goes in a separate task. The snapshot is
updated before sending, so a lost notice is not
repeated on the next comparison.

Each outcome remains in the action log —actor
`podpot`, action `webhook`, target the service, result
`ok` or `error`— and is seen in latest actions. See
`docs/ultimas-acciones.en.md`.
