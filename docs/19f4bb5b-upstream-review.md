# SIGFM review notes · 2026-12-20

Target [Sergey’s development branch](https://gitlab.freedesktop.org/ssubbotin/libfprint/-/tree/19f4bb5b26d1cf1a0e2cbfaf8939c90dca0b1ad7)
at `19f4bb5b26d1cf1a0e2cbfaf8939c90dca0b1ad7`. Both diffs are relative to
the libfprint root. The benchmark files are specific to this branch.

## Hardware result

On a Mi NoteBook Ultra (10a5:9200, firmware 11.26.1.44), the strict build
completed five enrollment stages, accepted the enrolled finger with a gallery
warning and rejected a different finger. After the second patch, a fresh
enrollment and the same two checks completed without the warning. Each run
used one comparison per finger. The reported false acceptance risk remains open.
See the [audit](fpc1022-19f4bb5b-audit.md) for scope and build details.

Both mail patches were applied with `git am` in the order below on a clean
checkout of the pin. The resulting tree matched the tested source exactly.

## Patch series

1. [sigfm: fix strict builds of tests and benchmark](../patches/19f4bb5b-sigfm-strict.patch)
   declares the test comparison operator and removes an unused counter.
   The benchmark still derives reported rates from recorded scores.
2. [libfprint: retain fresh SIGFM scans on successful identification](../patches/19f4bb5b-sigfm-gallery.patch)
   exempts pairs of SIGFM prints from the scan equality check. Gallery
   membership of the matched template, raw print checks, matching and
   thresholds are unchanged. The virtual worker now fails on a missing scan.

## Reproduce with bundled fixtures

From a clean checkout of the pin, set PATCHES to the absolute directory
containing both diffs. Run inside an isolated development environment with
OpenCV, doctest, introspection and the virtual image driver available.

```sh
git apply "$PATCHES/19f4bb5b-sigfm-strict.patch"
git apply --include=tests/benchmark-matching.py "$PATCHES/19f4bb5b-sigfm-gallery.patch"
meson setup strict --wrap-mode=nodownload --werror -Ddrivers=all -Ddoc=false -Dinstalled-tests=false
meson compile -C strict
meson compile -C strict sigfm-bench
meson test -C strict --print-errorlogs benchmark-matching-smoke
```

The test should fail with `successful virtual image verification lost the scanned print`
and the original gallery warning. Apply the remaining hunk and repeat.

```sh
git apply --include=libfprint/fpi-device.c "$PATCHES/19f4bb5b-sigfm-gallery.patch"
meson compile -C strict
meson test -C strict --print-errorlogs benchmark-matching-smoke
meson test -C strict --no-suite data
meson test -C strict udev-hwdb
strict/libfprint/sigfm/sigfm-tests
```

Observed the failure and subsequent pass using the smoke script directly
with two gallery samples and threshold 24. After the fix all three worker
stderr streams were free of the gallery warning. 131/131 Meson tests,
udev-hwdb and 9/9 SIGFM cases (29 assertions) passed. Metainfo validation
was excluded. The live repeat checked decisions and warning output. Only the
virtual test asserted that the API returned the scanned print.
