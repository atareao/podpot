# Action jobs
[Español](trabajos-de-accion.md)

Actioning no longer blocks the request: Start, Stop and Restart of
card, service and resource are born as background jobs
with live progress and output mixed into the card's logs,
as in dockrs. Down is also born as a job, with
an exact plan confirmed beforehand; see
[`down-con-lista-exacta.en.md`](down-con-lista-exacta.en.md). Build
is born the same way, with a light plan and without restarting containers; see
[`build-separado.en.md`](build-separado.en.md). Update too, with
an exact plan, sources in sequence and restarting only what
was running and changed digest; see
[`update-manual.en.md`](update-manual.en.md).

## How they are born and how they answer

- The whole preflight is judged before creating anything: what is blocked
  —own card stopped, reauthentication pending, unrecognized
  unit— answers `200` with the blocked result per
  item, with no job pretending to run.
- What passes the preflight answers **`202`** with the job in
  queue or already in progress. It is a documented API break from the
  previous synchronous response.
- The card actions only its `.container` files; shared
  resources are actioned from their own page. The result remains per
  item and a partial is stated as partial, never a summarized success.

## Queue, serialization and cancellation

- Jobs are serialized by exclusion keys: the actioned
  card, the service's card, or for a resource every
  card that uses it plus the resource itself. Two jobs with
  crossing keys do not run at the same time; the others do, up to
  four in progress.
- The second action on a busy card is born queued and is
  stated as queued on its card, with a button to cancel it. Only
  what is queued is cancelled: what has started finishes, and asking to cancel it
  answers `409 job_not_cancellable`.
- `GET /api/v1/jobs/{id}` queries the job and
  `POST /api/v1/jobs/{id}/cancel` cancels what is queued, with the
  actor logged.

## Progress, output and log

- The `GET /api/v1/jobs/stream` channel sends the snapshot of
  active and recent jobs on connecting —reloading mid-job
  finds it again— and the whole job on every change.
- The job output is retained bounded —500 lines, line
  trimmed to 8 KiB showing the trim— and enters as action lines
  in the log stream of each affected card, with a distinguishable origin
  and without being written to the journal. A resource with no
  cards leaves its output only in the job.
- Each item is logged in podpot's journal with user,
  card, action and result, with no content and no secrets. The
  latest-actions view shows it on the main screen.

## Window and restart

- Jobs live in bounded memory: the last 100, never
  evicting an active one. Restarting podpot loses the window and
  it is stated: querying an absent job answers
  `404 job_not_found` without faking an outcome. The real state is read
  from the units and the log remained in the journal.
- The own card remains protected: Stop and Down blocked with
  a reason and Restart with a cut warning and recent reauthentication.
