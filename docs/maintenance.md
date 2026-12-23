# Package maintenance and releases

## What happens when official libfprint updates

`libfprint-fpcmoh` is a different package name that provides and conflicts with
`libfprint`. A normal system upgrade therefore does not usually replace it with
the official package. This avoids silently losing device support, but also means
the pinned package can miss upstream security, ABI, dependency, and compatibility
fixes. Treat every official update as a review signal.

## Weekly checks

Every Monday at 03:17 UTC (08:47 IST), Watch upstream libfprint builds the
pinned Arch package, checks its extracted library for missing dependencies
and symbols, and retains artifacts for seven days. A second isolated CI job
reads the same commit from `packaging/libfprint-fpc1022/PKGBUILD` and
runs strict builds, SIGFM, virtual matching, Meson and hwdb checks.
Neither build applies the historical driver patches. Ubuntu coverage awaits PR #3.

The report compares Arch libfprint, OpenCV, OpenSSL, both MR heads, states,
merge statuses and discussion counts, the development device list, the
research branch and the recipe pin against `packaging/upstream-baseline.json`.
Review changes before updating that file. A development listing requires
separate release confirmation. CI cannot inspect locally installed libraries.

The reporter refreshes the open bot issue and comments when the report
changes. A failed lookup marks the run failed. Use manual dispatch on main
to retry. If GitHub disables scheduling after inactivity, enable the workflow
in Actions. A disabled workflow cannot send its own reminder.

The [reported false accept](https://gitlab.freedesktop.org/libfprint/libfprint/-/merge_requests/570#note_3640128)
remains unresolved. Keep testing isolated even when all checks pass.

## Updating the package safely

1. Check whether `10a5:9200` has entered an official libfprint release. If so,
   A/B test the signed stock package and retire the downstream build if it works.
2. If support remains unmerged, review the new MR !570 head or rebase its FPC
   driver and SIGFM dependency onto the target libfprint release.
3. Update `_commit`, `pkgver`, source SHA-256, and `pkgrel` in the PKGBUILD.
4. Reapply only patches that are still necessary. A patch failing to apply is a
   review event, not permission to bypass it.
5. Build in isolation; run Meson, SIGFM, hwdb, metadata, ABI, dependency, and
   privacy checks.
6. Inspect the package archive and preserve both the installed working package
   and an official signed rollback package.
7. Run the minimum live regression sequence: discovery/open/close, one genuine
   verification, one different-finger control, suspend/resume, then reboot.
8. Only after those gates pass should the updated package replace the working
   installation.

## GitHub Actions package workflow

`Build Arch package` supports three activation paths:

- manual dispatch: builds, tests, attests, and stores a workflow artifact;
- weekly caller: builds and checks a temporary artifact without releasing it;
- a `v*` tag: performs the same build and creates an experimental GitHub prerelease.

The job builds as an unprivileged user inside an ephemeral Arch container. It
installs build dependencies only in that container, runs the PKGBUILD test suite,
checks expected library/hwdb paths, produces `SHA256SUMS`, and creates a GitHub
artifact-provenance attestation. Arch runners may also emit a separate debug
symbols package; the workflow preserves and attests it alongside the required
primary package.

Release packages are experimental and unsigned. A checksum and GitHub
attestation improve integrity and provenance, but they are not substitutes for
an Arch packager signature or local review. Arch is rolling, so dependency
versions in future runner images can also change the resulting binary.

Create a release only after a successful manual run and reviewed version bump:

```bash
git tag -s v<version> -m "libfprint-fpcmoh v<version>"
git push origin v<version>
```

Tagging is an external publication action and should be performed deliberately.
