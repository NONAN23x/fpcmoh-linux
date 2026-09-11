# Ubuntu package

This directory builds a pinned, experimental Ubuntu package for the FPC Disum
`10a5:9200`/`10a5:9201` libfprint driver.

The package replaces `libfprint-2-2`, preserves its `libfprint-2.so.2` ABI, and
does not modify PAM or enroll fingerprints. Keep password access and review the
rollback command before installation.

## Dependencies

```bash
sudo apt-get install --no-remove build-essential cmake curl doctest-dev dpkg-dev fprintd libglib2.0-dev libgusb-dev libgudev-1.0-dev libopencv-dev libssl-dev libsystemd-dev libudev-dev meson ninja-build pkg-config systemd-dev
```

## Build and verify

```bash
./packaging/libfprint-fpcmoh-ubuntu/build.sh
./packaging/libfprint-fpcmoh-ubuntu/verify-package.sh dist-ubuntu/*.deb
```

The builder never invokes `sudo`, accesses the sensor, changes PAM, installs its
output, or enrolls a fingerprint. It verifies the pinned source checksum, starts
from a fresh extraction, runs SIGFM and Meson tests, derives runtime dependencies
with `dpkg-shlibdeps`, and normalizes timestamps for repeatable packages.

## Installation and rollback

Inspect APT's proposal and install only if it replaces `libfprint-2-2` without
removing authentication packages:

```bash
sudo apt-get install --no-remove /absolute/path/to/package.deb
```

Find the official candidate with `apt-cache policy libfprint-2-2`, then roll
back using its exact version:

```bash
sudo apt-get install --reinstall --allow-downgrades libfprint-2-2=VERSION
```
