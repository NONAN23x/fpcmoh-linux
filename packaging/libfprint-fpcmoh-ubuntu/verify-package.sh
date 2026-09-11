#!/usr/bin/env bash
set -euo pipefail

if (($# != 1)); then
  printf 'Usage: %s path/to/package.deb\n' "$0" >&2
  exit 2
fi

package_path=$(realpath "$1")
audit_dir=$(mktemp -d)
trap 'rm -rf "$audit_dir"' EXIT
dpkg-deb --info "$package_path"
dpkg-deb --extract "$package_path" "$audit_dir"

library=$(find "$audit_dir/usr/lib" -name 'libfprint-2.so.2.0.0' -type f -print -quit)
[[ -n "$library" ]]
readelf -d "$library" > "$audit_dir/dynamic-section"
grep -Fq 'Library soname: [libfprint-2.so.2]' "$audit_dir/dynamic-section"
strings "$library" > "$audit_dir/library-strings"
grep -Fq 'FPC MOH Fingerprint Sensor' "$audit_dir/library-strings"
grep -Fq 'usb:v10A5p9200*' "$audit_dir/usr/lib/udev/hwdb.d/60-autosuspend-libfprint-2.hwdb"

find "$audit_dir" \( -path '*/etc/*' -o -path '*/pam.d/*' \) \
  > "$audit_dir/forbidden-paths"
if [[ -s "$audit_dir/forbidden-paths" ]]; then
  printf 'Refusing package containing /etc or PAM files.\n' >&2
  exit 1
fi

if [[ -x /usr/libexec/fprintd ]]; then
  readelf --dyn-syms --wide /usr/libexec/fprintd \
    | awk '$7=="UND" && $8 ~ /^fp_/ {sub(/@.*/, "", $8); print $8}' \
    | sort -u > "$audit_dir/needed"
  readelf --dyn-syms --wide "$library" \
    | awk '$7!="UND" && $8 ~ /^fp_/ {sub(/@.*/, "", $8); print $8}' \
    | sort -u > "$audit_dir/exported"
  if ! comm -23 "$audit_dir/needed" "$audit_dir/exported" \
      > "$audit_dir/missing" || [[ -s "$audit_dir/missing" ]]; then
    printf 'Package is missing symbols required by fprintd:\n' >&2
    sed 's/^/  /' "$audit_dir/missing" >&2
    exit 1
  fi
fi

sha256sum "$package_path"
printf 'Package verification passed. No PAM or /etc files are present.\n'
