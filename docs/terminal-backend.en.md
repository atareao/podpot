# Terminal in the panel and in the backend
[Español](terminal-backend.md)

The terminal only enters inside the container of a
running service, with whatever shell the container has
and the user it already uses. No terminal on the
host, none on externals and none on the own card:
that shell would run next to the socket, the bus and the
secrets. This document describes the terminal made in
PRs 3 and 4 of phase 4: backend behind the lock and
panel view with deferred xterm.js.

## The route and its guards

`GET /api/v1/model/entities/{file}/terminal/stream` is
a WebSocket behind the lock: gate with revalidated
allowlist, allowed Host, judged Origin and
recent reauthentication —last authentication at most
15 minutes ago— checked before accepting the
upgrade and before creating any exec. With no session on
loopback the reauthentication guard passes, as in the
rest of the sensitive actions. No token in the URL: the
session travels in its cookie as in the other channels.

Identity is the service file resolved against
the model, with no fallback to the raw container name.
The real container rules: valid file, no blocking
due to discrepancy, present and running. The unit may
be inactive if the container runs; reality
rules.

The session is opened whole —shell probes and exec
started— before accepting the upgrade. Earlier rejections
answer in the usual envelope with a
stable code, without opening a stream or creating a session:

- `404 unit_not_found`: unknown or not a service.
- `403 protected_unit`: the own card.
- `403 reauth_required`: authentication too old.
- `409 terminal_container_not_running`: stopped, failed,
  paused, with no container or unreliable identity.
- `409 terminal_session_already_open`: that service already
  has a terminal.
- `409 terminal_session_limit`: there are already four open.
- `422 terminal_no_shell`: no shell from the list.
- `503 terminal_unavailable`: Podman does not answer or its
  layer is degraded.

No rejection carries the socket path, credentials
or content.

A browser WebSocket does not expose the body of that
pre-upgrade rejection, so the panel asks
afterwards at `POST /api/v1/model/entities/{file}/terminal/check`,
behind gate, Host, Origin, CSRF header and
reauthentication. The diagnosis repeats the
checks in the same order —model, own,
container running, limits looked at without reserving and
shell probed— and answers the same code and message, or
the shell it would open if it already can. It does not reserve a slot,
does not open a session and does not log: the opening attempt was already
logged exactly once.

## In the panel

Each service carries a *Terminal* button on its card and on
its detail. Running, it opens the dialog; stopped, failed,
blocked, with the file invalid or own, it is
disabled with the reason written next to the button. On
resources and externals it is not offered.

The dialog loads xterm.js and its fit addon only when
opening it, in its own deferred chunk with a guarded
budget: the first panel load does not pay for it. The
view fits the terminal to the dialog, declares that size
in the query when opening, sends the resize when the
size changes and shows the chosen shell when the
opening event arrives. If opening is rejected, the
reason comes from the diagnosis and is shown as is; if it is
for lack of recent reauthentication, it guides to the
step-up and on return it is confirmed by pressing the button
again, without opening on its own. Closing the dialog unmounts the
view, closes the WebSocket and kills the session; there is no
minimized terminal and no automatic reconnection if the container
stops halfway, whose closing is shown with its reason.
The terminal does not write to the card log stream
or mix with it.

## The shell

It is searched in fixed order `/bin/bash`, `/bin/sh`,
`/bin/ash`, probing each candidate with a short exec
without tty before opening. If none exists it is stated and
one is not invented. The session runs with no user declared
in the exec —the one the container already uses, without elevating to
root by default—, without privileges and with a minimal environment
of only `TERM=xterm-256color`. No inheriting podpot
variables or passing secrets.

## Message protocol

The initial size travels in the query —`cols` and `rows`,
default 80 by 24, bounds 2 to 500 columns and 1 to 300
rows; out of bounds, `400`— and resizing corrects it
afterwards.

- Client to server, binary: tty input as
  is, capped at 64 KiB per message.
- Client to server, JSON text: only resize
  control, with columns and rows within bounds.
  Unreadable, unknown or out-of-bounds control is
  ignored without killing the session.
- Server to client, binary: tty output in
  chunks of up to 32 KiB, retaining nothing beyond the
  bridge.
- Server to client, JSON text: `ready` with the chosen
  shell on opening and `closed` with reason and explanation
  before a server-initiated closing
  —`shell_exited`, `container_stopped` or `error`—.

## Limits and death of the session

One session per service and four in total, with the slot
reserved before creating the exec and released also
when opening fails or the upgrade does not complete.
There is no invented inactivity limit.

The session dies when the WebSocket closes: closing the
tab closes the hijacked stream —end of input and
hangup for the shell— and removes the exec session with
forcing through the libpod surface of the API, which is the
only way to kill an exec via API. If the container
stops halfway, the closing is stated with reason
`container_stopped` and it does not reconnect on its own to the
new instance: opening another terminal is the decision of
whoever is looking, with their reauthentication if due.

## Logging without keystrokes

Opening and rejections for no shell, stopped
container, own and limits stay in the action
log with actor, service file and result, and
are shown in recent actions with the label
*Terminal*. Never what was typed, the output, the chosen
shell or the size: which service, not what was done
inside. Closing is not logged; opening already says
who entered and when.

## What remains to be tested on a real machine

This is part of the release gate, which remains
open: the exec with hijack through the compat API against
Lorenzo's real Podman —hijacked start response,
initial size and forced removal—,
a shell that ignores the hangup when closing the tab,
the view with xterm.js in the real browser with its CSP
and lightness with sessions open. Here it was tested against
a fake Podman over a unix socket that speaks the
fixed protocol and against the echo double; against the
real Podman it can only be tested on his machine.
