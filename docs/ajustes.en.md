# Settings in HOME
[Español](ajustes.md)

Status: done in PR 1 of phase 5, with the default policy
ruling from PR 2: it affects new services and can be
applied to existing ones with an exact list —see
`docs/politica-autoactualizacion.en.md`—. The check
frequency and time and the available notice rule from
PR 5; the rollback period rules from PR 6 —see
`docs/vuelta-atras-manual.en.md`— and the automatic window
rules from PR 7 —see
`docs/vuelta-atras-automatica.en.md`—; the webhook rules
from PR 1. The language rules from PR 4 of phase 6.

Operating preferences live on the panel's *Settings* page,
saved in `~/.config/podpot/settings.toml` and applied
without restarting podpot. Startup and lock are not
touched from there: port, allowed hosts, OIDC and secret
stay in the Quadlet. With no database: settings in HOME,
audit in the journal and update state in
`~/.local/state/podpot/update-state.toml`, separate from
the preferences because one is edited by a person and the
other is written by podpot.

Absolute `XDG_CONFIG_HOME` and `XDG_STATE_HOME` are
respected; a relative one is ignored and it is said on the
page. Each value shows its origin: safe default value,
Settings file or inherited variable.

## HOME mount

The complete deployment mounts the whole of HOME writable
and at the same path inside and outside —`Volume=%h:%h`,
see [`docs/despliegue.en.md`](despliegue.en.md)—, and
settings and state live inside with no mount of their own.
With HOME unreachable or not writable, Settings is shown
read-only with the exact mount that is missing: persistence
is not faked in memory or inside the container.

## What is saved

- Default policy for new services: no auto-update,
  registry or local. It rules in the template of every
  new service and can be applied to existing ones with
  an exact list and confirmation.
- Periodic check: off, hourly, every 6 hours, daily or
  weekly on Monday, with a chosen time for the daily and
  the weekly. It rules from saving, coordinated with
  the native timer.
- Webhook notice of an available update, off by default.
- Webhook URL for failure and recovery, empty to switch
  off. It rules on saving, without restarting.
- Panel language: automatic, Spanish or English. Automatic
  follows the browser only as a birth value; the express
  choice rules from saving, instantly and without
  restarting, from the header selector or from this page,
  over the same preference. Changing it does not ask for
  reauthentication and stays in the record. The whole
  panel is already bilingual and so are the living
  guides, each with its twin in the other language.
- Automatic rollback window, from 1 to 60 minutes —it
  rules on arming the observation, without rewriting open
  windows—, and protection period for the previous image,
  from 1 to 90 days, which rules in manual rollback from
  PR 6.

Safe birth values: no auto-update by default, daily check
at 04:00, available notice off, automatic language, a
10-minute window and a 7-day period.

## Safe saving

Saving writes atomically —temporary file in the same
directory, `0600` permissions, `fsync` and rename— in a
`0700` directory, because the file carries the webhook
URL. An unknown key is kept and warned about by name. An
invalid value rejects the whole save with the error by
key. If the file changed outside since it was read, saving
blocks and it has to be reloaded: it is not stepped on in
silence. A corrupt file does not bring down startup: the
safe values rule, the error is shown in Settings and no
save overwrites it without a prior copy with a timestamp
next to it.

Each save stays in the actions record with actor and
result, without the webhook URL. Changing the URL
—setting it, changing it or switching it off— asks for
recent reauthentication, because it is a new outbound
destination; saving the rest does not.

## Webhook move

Settings rules. If Settings declares a URL or an express
off, `PODPOT_WEBHOOK_URL` stays covered and the page says
so. If Settings says nothing and the variable exists, the
variable rules as an inherited seed and its origin is
shown; the first save from Settings writes a value or an
express off and from then on the variable no longer rules.
Saving rebuilds the notifier without restarting: switching
it on seeds the snapshot without warning about what has
already failed and switching it off stops comparing, zero
cost. See `docs/webhook.en.md`.

## Release gate

It stays open: settings persisted on Lorenzo's machine
with the example mount, the webhook moved against his real
receiver and lightness measured there enter into it before
`main` or release.
