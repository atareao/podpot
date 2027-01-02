# Publishing podpot: registry, version and rollback
[Español](publicacion.md)

Publishing is prepared, not executed. The release gate
stays open, without exception: the complete example tested
on Lorenzo's machine, lightness measured there with all
its conditions, the table in `docs/ligereza.en.md` filled
in and express approval before merging to `main` or
publishing anything. Until then the version is 0.3.1 and
the image may not exist in the registry yet: if the
version button says the registry does not know it, that is
what is to be expected, not a failure of your deployment.

## Registry and tags

The image lives in GHCR, GitHub's registry, because the
repository already lives there and there is no new account
or secret to maintain:

- `ghcr.io/atareao/podpot:X.Y.Z`, the exact semantic
  version of each release.
- `ghcr.io/atareao/podpot:latest`, the latest release, so
  it can be followed or rolled back by pinning the
  previous one.
- amd64 only, by settled decision. There is no
  multi-architecture manifest and no arm64 image.
- Manual updating: podpot does not update itself by
  default and has no button to update itself.

In production pin a version or a digest in the own Quadlet
and update by hand when you decide:

```ini
Image=ghcr.io/atareao/podpot:0.4.0
```

or, with the exact digest that the version button or the
registry shows:

```ini
Image=ghcr.io/atareao/podpot@sha256:...
```

`latest` in the example is only the starting point:
whoever leaves it that way accepts that a restart may
bring a new version without having chosen it. If you put
`AutoUpdate=registry` by hand in the own Quadlet, the
protected card shows it and warns of the cut, but it is
not the recommended path: the own one is updated by hand,
watching.

## Versioning

Semantic, with the house rule while the major is 0: a
breaking change raises minor instead of jumping to 1.0.0,
a feature raises minor and the rest raises patch, according
to the conventional commits since the last tag. 1.0 is
decided expressly when the gate is crossed and the
complete deployment is tested, not by accumulation. The
first release after the gate will be the next minor after
0.3.1 because of the accumulated breakages of phases 1 to
5, and the changelog will say it as such. The version
lives aligned in `backend/Cargo.toml`,
`backend/Cargo.lock`, `frontend/package.json` and
`.vampus.yml`; the publishing check fails if they differ.

## Checking whether there is a new version

On the updates page, the *Podpot version* section has the
*Check podpot version* button. Only when pressed does it
ask the registry of the own one's declared image —the
digest of `latest` and the tags to name the latest
semantic version—, without downloading layers, without
restarting, without automatic notice and without new
credentials. Without pressing there is no call: zero
telemetry, as with everything in podpot.

It shows the version of the running binary, the running
digest, the digest of `latest` and whether there is a new
version. Pinning a version in the Quadlet does not blind
the button: it asks about `latest` in the same repository,
so whoever pins still knows there is a new one. If the own
one is not identified, its image is local or the registry
does not answer, it says so with the reason and the way
out, without inventing a verdict. Each check stays in
latest actions with its summarised result, without the
full digest.

## Updating podpot by hand

1. Press the version button and note down the available
   version and digest, and the running digest: that is
   your rollback.
2. Download the new image without touching the running
   one:

   ```sh
   podman pull ghcr.io/atareao/podpot:X.Y.Z
   ```

3. Edit the own Quadlet —from the panel editor, validated,
   or over SSH— and pin the new version in `Image=`.
   Saving does not restart anything.
4. Restart the own unit knowing the panel is cut for a
   few seconds: from its card with a cut warning and
   reauthentication, or over SSH with
   `systemctl --user restart podpot.service`.
5. Check that it comes back: health at `/api/v1/health`,
   session, the deployment zone and the version button
   saying up to date.
6. Do not delete the previous image until you confirm the
   new one lives for a few days. Protected cleanup does
   not offer what is referenced, but a previous
   unreferenced one may be offered as an orphan: leave it
   alone until your period has passed.

## Rolling back

If the new one fails, the way back is to pin the previous
one and restart; a down panel cannot revert itself, so the
procedure is over SSH:

1. Edit the own Quadlet and pin the previous version or
   its exact digest, the one you noted down before
   updating:

   ```ini
   Image=ghcr.io/atareao/podpot@sha256:...
   ```

2. If the previous image is no longer on disk, download
   it: `podman pull` of that version or digest.
3. Reload and restart:

   ```sh
   systemctl --user daemon-reload
   systemctl --user restart podpot.service
   ```

4. Check health, session and version on the way back, and
   leave the image that failed on disk until you
   understand why: deleting it deletes the evidence.

Settings, state, copies and Quadlets live in HOME and the
image does not touch them: rolling back the version does
not roll back data. If a future release migrated a format,
its changelog would have to say so before you install it.

## The release workflow, audited without running it

`.github/workflows/release.yml` has existed since before
phase 6 and has never been run against the gate. Audited
dry in PR 3 of phase 6; touching it requires the GitHub
web interface with Lorenzo's session, because the GitHub
app has no workflows permission. None of what is below
goes in until he applies it there, and the workflow is not
taken as tested until its first run after the gate, with
him present.

What it does today: it triggers only on pushing to `main`,
with the guard of the `chore: release` commit against the
loop; it checks the publishing baseline before bumping; it
decides the bump by conventional commits with the minor
for breakage rule in 0.x —with no previous tag the range
is the whole history and the first release comes out
minor—; it raises the version with vampus in Cargo and the
frontend and refreshes only podpot's entry in the lock; it
checks that the target tag does not exist; it generates
the changelog with git-cliff; it commits, tags annotated
and pushes `main` and the tag; it builds the image and
publishes it in GHCR with version and `latest`; it opens
the GitHub Release; and it resyncs `development` warning
without bringing down the release if there is a conflict.
It never triggers from `development`, it never updates
podpot on any machine and it never skips the gate: merging
to `main` is the express decision that triggers it.

What the audit asks to change, in order of severity:

1. **The image job builds the wrong commit.** Its checkout
   without `ref` brings the commit that triggered the
   workflow, prior to the bump that `prepare` pushes to
   `main`: the image would carry the binary with the old
   version tagged as new. Exact fix, in the `image` job:

   ```yaml
       - uses: actions/checkout@v4
         with:
           ref: ${{ needs.prepare.outputs.tag }}
   ```

2. **The architecture is not pinned.** amd64 only is a
   settled decision and today the runner meets it by
   accident. In the build step:

   ```yaml
           platforms: linux/amd64
   ```

3. **Broad permissions for all jobs.** The top block gives
   contents and packages write to all three. Minimums per
   job: `prepare` with `contents: write`, `image` with
   `contents: read` and `packages: write`, `release` with
   `contents: write`, and the top block out. The
   administrator token that `prepare` uses to push to
   `main` is still needed with a ruleset in a personal
   repo; that it be of minimum scope and only for this
   repo stays in Lorenzo's hands.
4. **Unpinned tools.** Actions by major tag, the toolchain
   from `master`, vampus from the HEAD of its repo and
   git-cliff at its latest version: a release should be
   built with the same thing that was audited. Pin by SHA
   or exact version before the first run.
5. **`git add -A` in the release commit** can sweep up any
   file that a step leaves in the tree. Limit it to the
   version files, the lock and the changelog.
6. **No test gate in the workflow.** It trusts the CI of
   the PR that merges to `main`; a direct push to `main`
   would publish without tests. Either branch protection
   that requires green CI, or a test job before `prepare`.
7. **No signing or attestation.** It is not asked for in
   this phase and is not sold as done: the integrity of
   whoever deploys is pinning version or digest, and the
   button shows the digest. Provenance attestation stays
   as a later improvement with its own permissions.

## Lightness per version

Each release publishes its measured lightness, not
promised: method and conditions in `docs/ligereza.en.md`,
with that version's figures and its digest. Without
measurement there is no figure, and the first release
waits for the baseline on Lorenzo's machine like the rest
of the gate.
