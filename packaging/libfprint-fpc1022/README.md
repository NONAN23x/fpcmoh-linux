# Experimental !570 candidate

Current experimental release recipe. Uses the same package name as the installed custom driver.
Installing it may enable fingerprint unlock through existing desktop policies.
Prefer passwords. See the [pilot limitations](../../docs/5796cc4e-hardware.md).

From this directory, prepare a temporary bare repository and fetch only the pinned revision:

```bash
LIBFPRINT_GIT_DIR=$(mktemp -d)
git init --bare "$LIBFPRINT_GIT_DIR"
git --git-dir="$LIBFPRINT_GIT_DIR" fetch --depth=1 https://gitlab.freedesktop.org/libfprint/libfprint.git 5796cc4e5aa394bec8b1057350fc6088f449b489
git --git-dir="$LIBFPRINT_GIT_DIR" archive --format=tar.gz --prefix=libfprint/ -o libfprint-5796cc4e.tar.gz 5796cc4e5aa394bec8b1057350fc6088f449b489
makepkg --cleanbuild
```

Requires git archive's default tar.gz compression. Verify the pinned checksum;
never skip mismatches. Only the hwdb test script gets a quoting fix for paths
with spaces. No driver patches. Keep the stock libfprint package cached for rollback. Do not rely on fingerprint unlock.
