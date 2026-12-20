# FPC1022 offline audit · 2026-12-20

Reviewed [Sergey Subbotin's development branch](https://gitlab.freedesktop.org/ssubbotin/libfprint/-/tree/19f4bb5b26d1cf1a0e2cbfaf8939c90dca0b1ad7)
at `19f4bb5b26d1cf1a0e2cbfaf8939c90dca0b1ad7`, nine commits after
`1f335cd5`. MR !570 still points at `ba10c939`. No source patches applied.

## Deployment decision

Keep isolated. The [author reported a false accept](https://gitlab.freedesktop.org/libfprint/libfprint/-/merge_requests/570#note_3640128)
on 10a5:9200 firmware 11.26.1.44. The new branch retains threshold 10
(`libfprint/drivers/fpc1022/fpc1022.h:106`) and accepts the first qualifying
gallery comparison (`libfprint/fpi-print.c:399`). Offline tests cannot establish
whether the reported false accept recurs on this revision.

- The driver now claims 9200 only. Update the old package's fpcmoh hwdb
  assertion before considering packaging.
- The driver ID changed to fpc1022. `fp_print_compatible` checks driver identity
  (`libfprint/fp-print.c:576`), so existing fpcmoh prints fail that check.
- Leave FP_PRINT_SCORE_LOG unset. When enabled, the matcher appends comparison
  metadata to a caller-specified file. Keep benchmark outputs private.

## Build evidence

Used Bubblewrap with fresh namespaces, read-only source and /usr, private
/dev and /tmp, no host home, USB, network or service sockets. GCC 16.2.1,
Meson 1.12.1, doctest 2.5.3, OpenCV 5.1.0, OpenSSL 4.1.1.

The strict build failed at `libfprint/sigfm/tests.cpp:23` because the
test-local cv::operator== lacks a prior declaration. Disabling warnings as
errors allowed the build to finish. The optional sigfm-bench target also
compiled with an unused impostor_hit warning at line 1036.

Commands inside the sandbox with /src mounted read-only and /out writable,
starting in /out. The first compile is the strict reproduction.

```sh
meson setup build /src --wrap-mode=nodownload --werror -Ddrivers=all -Ddoc=false -Dinstalled-tests=false
meson compile -C build -j 4
meson configure build -Dwerror=false
meson compile -C build -j 4
meson compile -C build -j 2 sigfm-bench
meson test -C build -j 3 --no-rebuild --no-suite data
meson test -C build --no-rebuild udev-hwdb
build/libfprint/sigfm/sigfm-tests
```

131/131 Meson tests passed including benchmark-matching-smoke. The separate
udev-hwdb test passed and generated output mapped 10a5:9200 to fpc1022.
Skipped metainfo validation. SIGFM passed 9 cases and 29 assertions.
The library resolves OpenCV .501 and OpenSSL .4 with no missing dependencies.
No hardware, enrollment, authentication or package installation tests.

## Strict rebuild and isolated probe

Applied [the local patch](../patches/19f4bb5b-sigfm-strict.patch) to the pinned
scratch checkout. It declares the test comparison operator before use and
removes a redundant benchmark counter. Matching behavior is unchanged.
Repeated setup in a fresh `strict` directory with warnings as errors throughout.
Default targets and sigfm-bench compiled. 131/131 Meson tests, udev-hwdb
and 9 SIGFM cases (29 assertions) passed. Metainfo validation excluded.

The [probe launcher](../tools/fpc1022-probe.sh) takes the temporary build
root containing src and out/strict, then a mode. Run --build to compile,
then --check with USB hidden. Expect ISOLATED_LIBRARY_OK and DEVICE_NOT_FOUND
with exit 1. Only the operator runs --live. It exposes read-only sysfs and
one matching USB node, initializes the session and closes it. Stop on error.
No image or template is needed. A successful probe does not test matching.

On 2026-12-20 the operator ran the isolated probe on the Mi NoteBook Ultra
after granting temporary USB access. The strict build recognized 10a5:9200 as
`fpc1022`, reported five enrollment stages, opened and closed successfully.
System fprintd still uses the older library.

## Isolated verification · 2026-12-20

In-memory enrollment completed five stages. One enrolled finger matched,
one different finger was rejected and the device closed cleanly. The match
triggered a gallery warning. At this revision, fpi-image-device.c:345 passes
the matched template and fresh scan separately. fpi-device.c:2273 exempts
NBIS alone from a strict gallery equality check. fp-print.c:634 requires
equal sample counts for SIGFM, so a single scan differs from a five-stage
template. The warning path drops the scan and retains the match. The
[offline regression and fix](19f4bb5b-upstream-review.md) preserve the scan.
With both patches, a fresh five-stage hardware enrollment succeeded. The
right index matched, the left index was rejected and the device closed
without a gallery warning. Authentication safety remains open.
