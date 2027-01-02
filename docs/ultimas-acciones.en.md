# Latest actions

[Español](ultimas-acciones.md)

Status: done in PR 6 of phase 3. The outcome of each
failed-and-recovery webhook notice —PR 7— is also recorded
here, with actor `podpot` and action `webhook`; see
`docs/webhook.en.md`.

Every podpot action is recorded in the journal of its own
unit, and the panel shows the latest 100 in their area of
the main screen: time, actor, action, target and result.
With no new database: the history lives where the record
already lived.

## What is recorded

- Starting, stopping and restarting, per item, with its
  card.
- Down, Build and Update, per item, including their plans.
- Creating, editing and restoring content, and opening,
  editing and restoring referenced files.
- Moving a service and renaming a card, with their plans.
- Layered deletion, with its plans and the joint outcome.
- Cancelling a queued job.
- Signing in, delicate reauthentication and signing out with
  a valid cookie.
- Allowlist denials: in the callback, in a request with a
  session outside the current list and in the refresh that
  no longer allows. A client that insists leaves a record on
  each attempt.

Signing out with no cookie or with an invalid cookie is not
recorded: there was no session to close and the route is
public. Reauthentication rejections with another user or
without fresh authentication are not recorded either: they
are rejections of the attempt, not allowlist denials.

Edited content and secrets are never recorded: which file,
not what was inside it. The actor is the `sub` of whoever
acts, or `sin-sesion` in loopback with no session.

## The mark

Each entry is emitted with a mark and a structured payload
in the message, in addition to the usual readable fields:

```text
podpot-accion {"v":1,"id":"...","ts":...,"actor":"...","action":"restart","target":"label:web/web.container","result":"ok"}
```

The mark is unequivocal and the payload carries exactly
those fields: version, unique identifier, time, actor,
action, target and result. The view only parses entries with
a valid mark; those before the mark are not shown, because
parsing the old format would be guesswork.

## Where it is read from

The view reads the tail of the journal of podpot's own unit
declared with `PODPOT_SELF_UNIT`, through the same journald
port as the card logs, with the directories from
`PODPOT_JOURNAL_DIRS`. It scans at most the unit's latest
2,000 entries and shows up to 100 actions, from most recent
to oldest. If the unit writes a lot, old actions may fall
outside the view even though they remain in the journal: it
is not an audit search engine.

The reading is merged with an in-memory window of the
process —the latest 100 since startup, fed by the same point
that emits to the journal— deduplicating by identifier, so
that what was just recorded appears even though the file
does not have it yet.

With no reachable journal, or with no declared identity of
its own, the view shows only that window and says so: source
in memory, reason in plain language and, when a mount is
missing, the exact mount that is missing, as in the logs.
An empty list in memory does not feign that nothing ever
happened: before startup there may be history that is not
seen there.

The API is `GET /api/v1/actions`, behind the gate in OIDC
mode and served in loopback with no session. The response
carries the source (`journal` or `memory`), the journal's
state and the list. With no parameters: neither filters nor
pagination. The panel refreshes by hand and when session
actions finish, without polling, because each reading reads
the journal on the server.

## What is missing

- Cleaning up orphans has also been recorded through the
  same mechanism since PR 5 of phase 4: plan and each item
  with category, identity and result, without content.
  Opening a terminal has been recorded since PR 3 of
  phase 4, with its label in the view and without anything
  that was typed.
- The real reading of podpot's own mounted journal on
  Lorenzo's machine is part of the release gate.
