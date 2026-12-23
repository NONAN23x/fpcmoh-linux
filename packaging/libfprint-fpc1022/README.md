# Experimental !570 candidate

Build only. Uses the same package name as the installed custom driver.
Installing it may enable fingerprint unlock through existing desktop policies.
Prefer passwords. See the [pilot limitations](../../docs/5796cc4e-hardware.md).

From this directory, using a local libfprint repository containing the reviewed commit:

```bash
git --git-dir="$LIBFPRINT_GIT_DIR" archive --format=tar.gz --prefix=libfprint/ -o libfprint-5796cc4e.tar.gz 5796cc4e5aa394bec8b1057350fc6088f449b489
makepkg --cleanbuild
```

Requires git archive's default tar.gz compression. Verify the pinned checksum;
never skip mismatches. Only the hwdb test script gets a quoting fix for paths
with spaces. No driver patches. The default release workflow is separate.
