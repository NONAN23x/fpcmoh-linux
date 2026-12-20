#!/usr/bin/env bash
# SPDX-License-Identifier: LGPL-2.1-or-later
set -euo pipefail
root=${1:?provide isolated build root and --build, --check or --live}
mode=${2:?specify mode}
here=$(dirname "$(realpath "$0")")
lib=$root/out/strict/libfprint
probe=$root/probe
case ${3:-open-close} in
  open-close) source_file=fpcmoh-open-close.c; program=open-close; limit=75s ;;
  session) source_file=fpc1022-session.c; program=session; limit=240s ;;
  *) exit 2 ;;
esac
[[ -O $root && ! -L $root && -f $lib/libfprint-2.so.2 ]] || exit 1
ulimit -c 0
box=(bwrap --unshare-all --die-with-parent --new-session --clearenv
  --setenv PATH /usr/bin --setenv HOME /tmp --setenv LANG C.UTF-8
  --ro-bind /usr /usr --symlink usr/lib /lib64 --symlink usr/lib /lib
  --symlink usr/bin /bin --dev /dev --proc /proc --tmpfs /tmp
  --ro-bind "$lib" /libprobe --chdir /tmp)
case $mode in
  --build)
    mkdir -p -m 700 "$probe"
    exec "${box[@]}" --ro-bind "$root/src/libfprint" /headers \
      --ro-bind "$here/$source_file" /probe.c --bind "$probe" /result \
      /bin/sh -ec 'cc -Wall -Wextra -Werror -DPROBE_DRIVER=\"fpc1022\" \
        -I/headers -I/libprobe /probe.c -L/libprobe -lfprint-2 \
        -Wl,-rpath,/libprobe $(pkg-config --cflags --libs gio-2.0) -o "/result/$1"' sh "$program"
    ;;
  --check) ;;
  --live)
    (( EUID != 0 )) || exit 1
    devices=()
    for path in /sys/bus/usb/devices/*; do
      [[ -r $path/idVendor && -r $path/idProduct ]] || continue
      [[ $(<"$path/idVendor") == 10a5 && $(<"$path/idProduct") == 9200 ]] || continue
      printf -v node '/dev/bus/usb/%03d/%03d' "$(<"$path/busnum")" "$(<"$path/devnum")"
      devices+=("$node")
    done
    [[ ${#devices[@]} == 1 ]] || { echo EXPECTED_ONE_10A5_9200; exit 2; }
    node=${devices[0]}
    [[ -c $node && -r $node && -w $node ]] || { echo "ACCESS_REQUIRED $node"; exit 2; }
    box+=(--ro-bind /sys /sys --dev-bind "$node" "$node")
    ;;
  *) exit 2 ;;
esac
exec timeout -k 5s "$limit" "${box[@]}" --ro-bind "$probe/$program" /probe \
  --setenv LD_LIBRARY_PATH /libprobe /bin/sh -ec '
    ldd /probe | grep -Fq "libfprint-2.so.2 => /libprobe/libfprint-2.so.2" || exit 3
    echo ISOLATED_LIBRARY_OK
    exec /probe'
