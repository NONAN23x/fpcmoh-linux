#!/usr/bin/env bash
set -euo pipefail

package_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(cd "$package_dir/../.." && pwd)
. "$package_dir/upstream.env"

required_commands=(curl sha256sum tar meson ninja pkg-config cmake c++ dpkg-deb dpkg-shlibdeps dpkg-architecture readelf strip)
missing=()
for command_name in "${required_commands[@]}"; do
  command -v "$command_name" >/dev/null 2>&1 || missing+=("$command_name")
done
if ((${#missing[@]})); then
  printf 'Missing commands: %s\n' "${missing[*]}" >&2
  printf 'Install the documented Ubuntu build dependencies and retry.\n' >&2
  exit 2
fi

for module in glib-2.0 gio-unix-2.0 gobject-2.0 gusb openssl opencv4 udev; do
  pkg-config --exists "$module" || {
    printf 'Missing pkg-config module: %s\n' "$module" >&2
    exit 2
  }
done

export LC_ALL=C
export TZ=UTC
export SOURCE_DATE_EPOCH=$FPCMOH_SOURCE_DATE_EPOCH

build_root="$repo_root/.ubuntu-build"
cache_root="$build_root/cache"
source_archive="$cache_root/source.tar.gz"
dist_dir="$repo_root/dist-ubuntu"
mkdir -p "$cache_root" "$dist_dir"
work_root=$(mktemp -d "$build_root/work.XXXXXX")
trap 'rm -rf "$work_root"' EXIT
source_dir="$work_root/libfprint-$FPCMOH_COMMIT"
build_dir="$work_root/build"
package_root="$work_root/pkgroot"

if [[ ! -f "$source_archive" ]] || \
   ! printf '%s  %s\n' "$FPCMOH_SOURCE_SHA256" "$source_archive" \
     | sha256sum --check --strict --status; then
  curl --fail --location --retry 3 --output "$source_archive" "$FPCMOH_SOURCE_URL"
fi
printf '%s  %s\n' "$FPCMOH_SOURCE_SHA256" "$source_archive" | sha256sum --check --strict

tar -xzf "$source_archive" -C "$work_root"

meson setup "$build_dir" "$source_dir" \
  --prefix=/usr \
  --libdir="lib/$(dpkg-architecture -qDEB_HOST_MULTIARCH)" \
  --buildtype=release \
  -Ddrivers=fpcmoh \
  -Ddoc=false \
  -Dinstalled-tests=false \
  -Dintrospection=false \
  -Dudev_rules=enabled \
  -Dudev_hwdb=enabled
meson compile -C "$build_dir"
"$build_dir/libfprint/sigfm/sigfm-tests"
meson test -C "$build_dir" --print-errorlogs --no-suite data

multiarch=$(dpkg-architecture -qDEB_HOST_MULTIARCH)
install -d \
  "$package_root/DEBIAN" \
  "$package_root/usr/lib/$multiarch" \
  "$package_root/usr/lib/udev/hwdb.d" \
  "$package_root/usr/lib/udev/rules.d" \
  "$package_root/usr/share/doc/libfprint-2-2" \
  "$package_root/usr/share/metainfo"
install -m 0644 "$build_dir/libfprint/libfprint-2.so.2.0.0" \
  "$package_root/usr/lib/$multiarch/libfprint-2.so.2.0.0"
strip --strip-unneeded "$package_root/usr/lib/$multiarch/libfprint-2.so.2.0.0"
ln -s libfprint-2.so.2.0.0 "$package_root/usr/lib/$multiarch/libfprint-2.so.2"
install -m 0644 "$build_dir/libfprint/70-libfprint-2.rules" \
  "$package_root/usr/lib/udev/rules.d/70-libfprint-2.rules"
"$build_dir/libfprint/fprint-list-udev-hwdb" \
  > "$package_root/usr/lib/udev/hwdb.d/60-autosuspend-libfprint-2.hwdb"
install -m 0644 "$build_dir/libfprint/org.freedesktop.libfprint.metainfo.xml" \
  "$package_root/usr/share/metainfo/org.freedesktop.libfprint.metainfo.xml"
install -m 0644 "$package_dir/README.package" \
  "$package_root/usr/share/doc/libfprint-2-2/README.fpcmoh"
install -m 0644 "$repo_root/LICENSE" \
  "$package_root/usr/share/doc/libfprint-2-2/copyright"
install -m 0644 "$package_dir/debian/triggers" "$package_root/DEBIAN/triggers"

mkdir -p "$work_root/debian"
: > "$work_root/debian/control"
runtime_depends=$(cd "$work_root" && dpkg-shlibdeps -O \
  -e"$package_root/usr/lib/$multiarch/libfprint-2.so.2.0.0" 2>/dev/null)
runtime_depends=${runtime_depends#shlibs:Depends=}

stock_version=$(dpkg-query -W -f='${Version}' libfprint-2-2 2>/dev/null || printf '1:1.94.10')
stock_version=${stock_version%%+fpcmoh.*}
package_version="${FPCMOH_PACKAGE_VERSION:-$stock_version+fpcmoh.${FPCMOH_COMMIT:0:9}.1}"
architecture=$(dpkg-architecture -qDEB_HOST_ARCH)
installed_size=$(du -sk "$package_root/usr" | awk '{print $1}')
maintainer=${FPCMOH_MAINTAINER:-FPC MOH local builder <root@localhost>}

sed \
  -e "s|@PACKAGE_VERSION@|$package_version|" \
  -e "s|@ARCHITECTURE@|$architecture|" \
  -e "s|@MAINTAINER@|$maintainer|" \
  -e "s|@INSTALLED_SIZE@|$installed_size|" \
  -e "s|@RUNTIME_DEPENDS@|$runtime_depends|" \
  -e "s|@SOURCE_COMMIT@|$FPCMOH_COMMIT|" \
  "$package_dir/debian/control.in" > "$package_root/DEBIAN/control"

package_filename="libfprint-2-2_${package_version#*:}_${architecture}.deb"
package_path="$dist_dir/$package_filename"
find "$package_root" -exec touch --no-dereference --date="@$SOURCE_DATE_EPOCH" {} +
dpkg-deb --build --root-owner-group -Zxz -z9 "$package_root" "$package_path"
sha256sum "$package_path"
printf 'Built %s\n' "$package_path"
