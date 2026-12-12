#!/bin/sh
# Repacks .deb files with xz at level 9, in place. Tauri's bundler compresses control.tar and data.tar with gzip;
# xz makes the Linux download smaller. The tar streams are recompressed without being unpacked, so every path,
# mode, owner, symlink and timestamp stays byte for byte as it was, and no root or fakeroot is needed. A deb that
# does not shrink is left untouched, and a deb that cannot be repacked and verified is never replaced.
#
#   scripts/linux-deb-xz.sh path/to/Plugcam_1.2.3_amd64.deb [more.deb ...]
#
# Every step is checked by hand: under dash `set -e` ignores failures inside pipelines and `&&`/`||` lists.
set -eu

die() {
  echo "linux-deb-xz: $*" >&2
  exit 1
}

[ "$#" -ge 1 ] || { echo "usage: $0 file.deb [file.deb ...]" >&2; exit 2; }

work=$(mktemp -d) || die "cannot make a temp dir"
copy=
trap 'rm -rf "$work"; [ -z "$copy" ] || rm -f "$copy"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Writes the plain tar behind archive member $1 to stdout.
untar() {
  case "$1" in
    *.tar) cat "$1" ;;
    *.tar.gz) gzip -dc "$1" ;;
    *.tar.xz) xz -dc "$1" ;;
    *.tar.zst) zstd -dc "$1" ;;
    *.tar.bz2) bzip2 -dc "$1" ;;
    *) return 1 ;;
  esac
}

for deb in "$@"; do
  # Absolute, so a name starting with "-" is never read as an option.
  case $deb in /*) abs=$deb ;; *) abs=$PWD/$deb ;; esac
  [ -f "$abs" ] || die "not a file: $deb"
  dpkg-deb -I "$abs" > /dev/null && dpkg-deb -c "$abs" > /dev/null || die "not a valid deb: $deb"

  members=$(ar t "$abs") || die "cannot list $deb"
  [ "$(printf '%s\n' "$members" | wc -l)" -eq 3 ] || die "unexpected members in $deb: $(printf '%s\n' "$members" | tr '\n' ' ')"
  first=$(printf '%s\n' "$members" | sed -n 1p)
  control=$(printf '%s\n' "$members" | sed -n 2p)
  data=$(printf '%s\n' "$members" | sed -n 3p)
  [ "$first" = debian-binary ] || die "unexpected first member in $deb: $first"
  case $control in
    control.tar | control.tar.gz | control.tar.xz | control.tar.zst) ;;
    *) die "unexpected control member in $deb: $control" ;;
  esac
  case $data in
    data.tar | data.tar.gz | data.tar.xz | data.tar.zst | data.tar.bz2) ;;
    *) die "unexpected data member in $deb: $data" ;;
  esac

  rm -rf "$work/in" "$work/out" "$work/new.deb" "$work/control.tar" "$work/data.tar" "$work/check.tar" || die "cannot clean $work"
  mkdir "$work/in" "$work/out" || die "cannot make dirs in $work"
  (cd "$work/in" && ar x "$abs") || die "cannot extract $deb"
  [ "$(cat "$work/in/debian-binary")" = 2.0 ] || die "unsupported deb format version in $deb"
  cp "$work/in/debian-binary" "$work/out/" || die "cannot copy debian-binary of $deb"

  untar "$work/in/$control" > "$work/control.tar" || die "cannot decompress $control in $deb"
  untar "$work/in/$data" > "$work/data.tar" || die "cannot decompress $data in $deb"
  xz -9 -T1 < "$work/control.tar" > "$work/out/control.tar.xz" || die "cannot compress control in $deb"
  xz -9 -T1 < "$work/data.tar" > "$work/out/data.tar.xz" || die "cannot compress data in $deb"
  # debian-binary has to be the first member.
  (cd "$work/out" && ar rcD "$work/new.deb" debian-binary control.tar.xz data.tar.xz) || die "cannot build the new archive for $deb"

  dpkg-deb -I "$work/new.deb" > /dev/null && dpkg-deb -c "$work/new.deb" > /dev/null || die "rebuilt deb invalid: $deb"
  dpkg-deb --fsys-tarfile "$work/new.deb" > "$work/check.tar" && cmp -s "$work/check.tar" "$work/data.tar" || die "rebuilt payload differs: $deb"

  before=$(wc -c < "$abs")
  after=$(wc -c < "$work/new.deb")
  if [ "$after" -lt "$before" ]; then
    # Next to the original, with its mode, so the final mv is an atomic rename on the same filesystem.
    copy="$abs.xz-$$"
    cp -p "$abs" "$copy" || die "cannot copy $deb"
    cat "$work/new.deb" > "$copy" || die "cannot write the repacked $deb"
    mv -f "$copy" "$abs" || die "cannot replace $deb"
    copy=
    echo "$deb: $before -> $after bytes"
  else
    echo "$deb: $before -> $after bytes, not smaller, left as it was"
  fi
done
