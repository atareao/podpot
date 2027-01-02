# Usage collector
[Español](consumo-colector.md)

Status: done in PRs 1 and 2 of phase 4. The collector
measures in the backend and the panel shows figures per card,
service and external, with a chart of the last 2 minutes
on the card and on the service detail.

## What is sampled and when it sleeps

- With at least one subscriber to the usage channel, every
  2 seconds the running containers in the model are measured:
  governed services and container externals. The own card
  too, with its usage visible like any card.
- With no subscribers for 15 seconds, the collector sleeps:
  it stops asking Podman for statistics and drops the window.
  On return, the first reading is immediate and the window
  is born empty; no chart from before is shown as if
  it were from now.
- The window keeps 60 samples per container and per
  card: the last 2 minutes. There is no history beyond that
  and no sample persistence; whoever needs hours, their
  monitoring system.
- Measurement goes through the Podman API on the user
  socket, one bounded request per container and at most
  four at a time. No Podman CLI in the image and without
  exposing the socket outside the machine.

## What each figure means

- CPU as a percentage of one core: 100 is one whole core and
  a card with several services can go over 100 without
  lying. It is calculated by delta between samples —container
  delta over system delta times cores, or over clock
  delta if the API does not give a usable system one—.
- The first sample of a container shows memory and CPU
  pending until the second, unless the response brings
  the previous usable sample and the calculation comes out whole.
  Pending is not zero.
- Memory in use in bytes, without the inactive cache when the
  response brings it, with its limit if the API gives it.
- The card sums only its running services with a sample;
  shared resources do not add up. If any of those
  running is missing, the aggregate is marked partial and carries the count
  of running, with sample and with CPU.
- Stopped or failed shows absence with a gap in the window,
  never zero painted as a measurement. A running external, its
  individual figure in its zone, with no new actions.

## Channel and degraded mode

`GET /api/v1/usage/stream` behind the gate and with the house
SSE guards: `usage` event with the whole snapshot on
connecting and in each cycle, heartbeat and reconnection like the
other channels. Subscribing wakes the collector; dropping the
stream puts it to sleep after the grace period. A lagging client that
loses snapshots is closed so it reconnects fresh.

With no reachable Podman socket, the channel opens degraded
with the reason and without invented figures, and the rest of the panel
remains habitable. A container whose measurement fails stays
degraded per item and makes its card partial, without
bringing down the cycle of the others. No sample goes to the
action log: measuring is nobody's action, and
errors do not publish the socket path.

## What remains to be tested on a real machine

Checking against Lorenzo's real Podman goes to the
release gate: statistics that match his version
floor, sampling cost with his cards and lightness
measured while watching with the collector awake, as well as at
rest. Closing this PR does not close that gate.

## How it looks in the panel

- Opening the main screen subscribes to the channel and that
  wakes the collector; leaving the screen drops it and
  after the grace period it sleeps. On return, the first reading is
  immediate and the chart is born from the new window, without the
  previous one painted as current. If the channel drops, the
  old figures are dropped and the wait is shown until
  reconnection brings a fresh snapshot.
- The card shows its aggregate and its chart; each
  service, its figures in its row and figures with a chart in
  its detail; the container external, its figures in its zone,
  with no new actions. Resources do not show usage:
  their weight is that of the services that use them.
- The chart is drawn in house with its own SVG, without a
  charting library: CPU and memory in two series, a gap
  where there was no sample with no line crossing a stopped one,
  window maxima in text and an accessible summary with
  current, maximum and missing services.
- CPU with one decimal and memory in the binary unit that
  applies, with its limit when the API gave it. Partial with
  its count, absence with a dash and reason, first CPU
  pending stated as pending and a degraded channel with
  a warning and reason, without invented figures and with the rest
  of the panel habitable.
- The header counts —total, running,
  stopped and failed— count services by state and are
  titled as counts: they are not usage and are not confused
  with the figures of each card.
