# podpot lightness: method and baseline
[Español](ligereza.md)

Podpot does not promise a consumption figure: it measures it and publishes it. There is
no memory or CPU budget fixed in advance; there is a method, measurement
with conditions and a table that is filled in with real data. Without measurement
no figure is invented, and the first release waits for the baseline
after the release gate.

## Method

The measurement is made on the real deployment, with the example Quadlet from
`examples/podpot.container`, not on a laboratory container:

1. Deploy podpot with the image that is going to be published and let it settle
   for a few minutes after startup.
2. Note the table's complete conditions: commit, image digest and size,
   Podman version, machine, number of Quadlet units
   listed in the panel, browser connected or not, logs open or not and
   actions in progress or not.
3. Measure at rest: panel closed, no browser connected, no logs
   open and no actions in progress.
4. Measure watching: panel open in the browser with the live listing,
   no logs open and no actions in progress. If it is also measured with logs
   open, that is a third row with its own conditions, not a mixture.
5. Measure the conditions the phases added, each in its own row:
   with the periodic check armed, during a check without
   downloading, with rollback watch in its window and with the
   complete deployment mounted —whole HOME, journal and generator— and,
   with the bilingualism dictionaries loaded. A
   condition that was not measured is stated as not measured, not inherited from another.
6. Each state is measured with repeated samples, not with a snapshot: the script
   takes one sample per second for the requested time and leaves the series
   ready to summarize as median and maximum.

The script is `scripts/measure-lightness.sh`. It measures an already
deployed container by name with Podman's statistics and the size of its
image. It prints no environment variables and no secrets:

```sh
bash scripts/measure-lightness.sh podpot 60
```

The first argument is the container name and the second, the
sampling seconds per state. The output carries a header with date,
Podman version, image, digest and size, and one line per sample with
resident memory and CPU. With that the table is filled in; the raw series is
kept alongside the measurement if it is to be audited.

What each figure means:

- **Resident memory:** the one Podman attributes to the container in each
  sample. The state's median and the observed maximum are published.
- **CPU:** the percentage Podman attributes to the container in each sample,
  with the same summary. A closed panel that sleeps should hover around zero;
  if not, that is published too.
- **Image size:** the one Podman keeps on disk for the deployed image,
  with its digest so it is known exactly what was measured.

## Baseline

Pending measurement on Lorenzo's machine with the real deployment,
before the first release after the gate. Until then this
table carries no figures: carrying them without measuring would be exactly the smoke that
this document exists to avoid.

| State | Commit | Image digest | Image size | Podman | Machine | Units listed | Browser | Logs | Median memory | Maximum memory | Median CPU | Maximum CPU |
|---|---|---|---|---|---|---:|---|---|---:|---:|---:|---:|
| At rest | pending | pending | pending | pending | pending | pending | closed | closed | pending | pending | pending | pending |
| Watching | pending | pending | pending | pending | pending | pending | open | closed | pending | pending | pending | pending |
| Periodic armed | pending | pending | pending | pending | pending | pending | closed | closed | pending | pending | pending | pending |
| During a check | pending | pending | pending | pending | pending | pending | open | closed | pending | pending | pending | pending |
| Watch in window | pending | pending | pending | pending | pending | pending | closed | closed | pending | pending | pending | pending |
| Complete deployment | pending | pending | pending | pending | pending | pending | open | open | pending | pending | pending | pending |

## How it is updated

Each release publishes its lightness with the same method: image version and digest,
image size, commit, machine, Podman version,
units listed and the condition rows above —at rest,
watching, periodic armed, during a check, watch in
window and complete deployment— with median and maximum memory and CPU
per row, or stated as not measured where it was not measured. It is added with date and
conditions, without deleting the previous ones. If a figure gets worse, it is
published all the same and explained; lightness is a project datum, not
a slogan.
