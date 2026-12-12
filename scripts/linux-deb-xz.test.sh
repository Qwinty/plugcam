#!/bin/sh
# Tests scripts/linux-deb-xz.sh on real .deb files. Linux or WSL only (needs ar, tar, gzip, xz and dpkg-deb); it is
# not part of the Windows `pnpm verify` gate.
#
#   sh scripts/linux-deb-xz.test.sh
set -u

here=$(cd "$(dirname "$0")" && pwd)
script=$here/linux-deb-xz.sh
T=$(mktemp -d)
trap 'chmod -R u+rw "$T" 2>/dev/null; rm -rf "$T"' EXIT
mkdir "$T/fx" "$T/tmp" "$T/run"
failed=0

ok() { echo "ok   $1"; }
bad() { echo "FAIL $1"; failed=$((failed + 1)); }
check() { label=$1; shift; if "$@"; then ok "$label"; else bad "$label"; fi; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
leftovers() { find "$T/run" "$T/tmp" -name '*.xz-*' -o -path "$T/tmp/tmp.*" | wc -l; }
size() { wc -c < "$1"; }
# Runs the script on the given debs with its temp dir inside the test dir, so a leaked temp dir shows up.
repack() { (cd "$T/run" && TMPDIR=$T/tmp sh "$script" "$@" 2>&1); }

# ---- Fixture: control + a mixed-ownership payload, written straight into the tar (an unprivileged user cannot chown).
mkdir -p "$T/fx/ctl" "$T/fx/root/usr/bin" "$T/fx/root/home/u"
cat > "$T/fx/ctl/control" <<'EOF'
Package: plugcam
Version: 9.9.9
Architecture: amd64
Maintainer: Test <t@example.invalid>
Installed-Size: 5000
Depends: adb, libayatana-appindicator3-1
Section: video
Priority: optional
Description: Phone as webcam
 Multi-line description
 with a second line.
EOF
printf '#!/bin/sh\nexit 0\n' > "$T/fx/ctl/postinst"
chmod 755 "$T/fx/ctl/postinst"
i=0
while [ "$i" -lt 40000 ]; do echo "phone camera stream frame adb scrcpy h264 decode $i"; i=$((i + 1)); done > "$T/fx/root/usr/bin/plugcam"
cp "$T/fx/root/usr/bin/plugcam" "$T/fx/root/home/u/secret"
chmod 755 "$T/fx/root/usr/bin/plugcam"
chmod 600 "$T/fx/root/home/u/secret"
ln -s plugcam "$T/fx/root/usr/bin/plugcam-link"
tar --numeric-owner --owner=0 --group=0 -cf "$T/fx/data.tar" -C "$T/fx/root" usr
tar --numeric-owner --owner=1000 --group=1000 -rf "$T/fx/data.tar" -C "$T/fx/root" home
tar --numeric-owner --owner=0 --group=0 -cf "$T/fx/control.tar" -C "$T/fx/ctl" .
gzip -9 -c "$T/fx/data.tar" > "$T/fx/data.tar.gz"
gzip -9 -c "$T/fx/control.tar" > "$T/fx/control.tar.gz"
echo 2.0 > "$T/fx/debian-binary"
echo extra > "$T/fx/extra"

# mkdeb OUT MEMBER... : an ar archive of the fixture members, in the order given.
mkdeb() { out=$1; shift; (cd "$T/fx" && rm -f "$out" && ar rc "$out" "$@"); }
mkdeb "$T/fx/good.deb" debian-binary control.tar.gz data.tar.gz

check "fixture is a valid deb with a 1000/1000 0600 file" sh -c "dpkg-deb -c '$T/fx/good.deb' | grep -q -- '-rw------- 1000/1000.*home/u/secret'"

# ---- 1. Happy path: shrinks, ownership, payload and control stay identical.
cp "$T/fx/good.deb" "$T/run/happy.deb"
dpkg-deb -c "$T/run/happy.deb" > "$T/fx/happy.list.before"
dpkg-deb -I "$T/run/happy.deb" control > "$T/fx/happy.control.before"
dpkg-deb --fsys-tarfile "$T/run/happy.deb" > "$T/fx/happy.fsys.before"
before=$(size "$T/run/happy.deb")
out=$(repack happy.deb); status=$?
echo "     $out"
check "1 happy: exit 0" test "$status" -eq 0
check "1 happy: smaller" test "$(size "$T/run/happy.deb")" -lt "$before"
check "1 happy: dpkg-deb -c identical" sh -c "dpkg-deb -c '$T/run/happy.deb' | cmp -s - '$T/fx/happy.list.before'"
check "1 happy: 1000/1000 0600 file kept" sh -c "dpkg-deb -c '$T/run/happy.deb' | grep -q -- '-rw------- 1000/1000.*home/u/secret'"
check "1 happy: payload byte-identical" sh -c "dpkg-deb --fsys-tarfile '$T/run/happy.deb' | cmp -s - '$T/fx/happy.fsys.before'"
check "1 happy: control byte-identical" sh -c "dpkg-deb -I '$T/run/happy.deb' control | cmp -s - '$T/fx/happy.control.before'"
check "1 happy: members are xz, in order" sh -c "[ \"\$(ar t '$T/run/happy.deb' | tr '\n' ' ')\" = 'debian-binary control.tar.xz data.tar.xz ' ]"
check "1 happy: no leftovers" test "$(leftovers)" -eq 0

# ---- 4. Not smaller: the repacked deb again.
cp "$T/run/happy.deb" "$T/run/xz.deb"
want=$(sha "$T/run/xz.deb")
out=$(repack xz.deb); status=$?
echo "     $out"
check "4 not smaller: exit 0" test "$status" -eq 0
check "4 not smaller: says so" sh -c "echo '$out' | grep -q 'not smaller'"
check "4 not smaller: file unchanged" test "$(sha "$T/run/xz.deb")" = "$want"
check "4 not smaller: no leftovers" test "$(leftovers)" -eq 0

# fails NAME FILE [ARGS...] : the script exits non-zero, FILE is byte for byte as it was, nothing is left behind.
fails() {
  name=$1; file=$2; shift 2
  want=$(sha "$T/run/$file")
  out=$(repack "$@"); status=$?
  echo "     $out" | head -n 2
  check "$name: exit non-zero" test "$status" -ne 0
  check "$name: input unchanged" test "$(sha "$T/run/$file")" = "$want"
  check "$name: no leftovers" test "$(leftovers)" -eq 0
}

# ---- 2. The R2 repro: a valid control archive and a truncated data.tar.gz.
mkdir "$T/fx/trunc"
cp "$T/fx/debian-binary" "$T/fx/control.tar.gz" "$T/fx/trunc/"
head -c $(($(size "$T/fx/data.tar.gz") / 2)) "$T/fx/data.tar.gz" > "$T/fx/trunc/data.tar.gz"
(cd "$T/fx/trunc" && ar rc ../trunc.deb debian-binary control.tar.gz data.tar.gz)
check "2 truncated data: dpkg-deb -I still accepts it" sh -c "dpkg-deb -I '$T/fx/trunc.deb' > /dev/null 2>&1"
check "2 truncated data: dpkg-deb -c rejects it" sh -c "! dpkg-deb -c '$T/fx/trunc.deb' > /dev/null 2>&1"
cp "$T/fx/trunc.deb" "$T/run/trunc.deb"
fails "2 truncated data" trunc.deb trunc.deb

# ---- 3. A decompressor that prints a little and exits 1, behind a pipeline's successful last command.
mkdir "$T/stub"
# It leaves the control archive alone and breaks only the payload, which `dpkg-deb -I` does not read.
printf '#!/bin/sh\ncase "$*" in *control*) exec /usr/bin/gzip "$@" ;; esac\necho called >> "%s/stub.called"\nprintf partial\nexit 1\n' "$T" > "$T/stub/gzip"
chmod 755 "$T/stub/gzip"
cp "$T/fx/good.deb" "$T/run/stubbed.deb"
if PATH=$T/stub:$PATH dpkg-deb -c "$T/run/stubbed.deb" > /dev/null 2>&1 && [ ! -e "$T/stub.called" ]; then
  want=$(sha "$T/run/stubbed.deb")
  out=$(cd "$T/run" && PATH=$T/stub:$PATH TMPDIR=$T/tmp sh "$script" stubbed.deb 2>&1); status=$?
  echo "     $out" | head -n 2
  check "3 failing gzip: exit non-zero" test "$status" -ne 0
  check "3 failing gzip: the stub ran" test -e "$T/stub.called"
  check "3 failing gzip: input unchanged" test "$(sha "$T/run/stubbed.deb")" = "$want"
  check "3 failing gzip: no leftovers" test "$(leftovers)" -eq 0
else
  bad "3 failing gzip: dpkg-deb uses the gzip binary itself, so the stub cannot reach only the script"
fi

# ---- 5. Several files: all repacked; a bad one fails the run and stays as it was.
cp "$T/fx/good.deb" "$T/run/a.deb"
cp "$T/fx/good.deb" "$T/run/b.deb"
bigA=$(size "$T/run/a.deb")
out=$(repack a.deb b.deb); status=$?
check "5 multi: exit 0" test "$status" -eq 0
check "5 multi: both smaller" test "$(size "$T/run/a.deb")" -lt "$bigA" -a "$(size "$T/run/b.deb")" -lt "$bigA"
cp "$T/fx/good.deb" "$T/run/ok.deb"
echo garbage > "$T/run/garbage.deb"
fails "5 multi: ok.deb then a bad one" garbage.deb ok.deb garbage.deb
check "5 multi: the good one before the bad one was repacked" test "$(size "$T/run/ok.deb")" -lt "$bigA"
fails "5 missing file" garbage.deb garbage.deb does-not-exist.deb

# ---- 6. A name that starts with a dash.
cp "$T/fx/good.deb" "$T/run/-x.deb"
out=$(repack -x.deb); status=$?
echo "     $out"
check "6 leading dash: exit 0" test "$status" -eq 0
check "6 leading dash: smaller" test "$(size "$T/run/-x.deb")" -lt "$bigA"

# ---- 7. Wrong member order, and a 4th member.
mkdeb "$T/fx/order.deb" control.tar.gz debian-binary data.tar.gz
cp "$T/fx/order.deb" "$T/run/order.deb"
fails "7 control first" order.deb order.deb
mkdeb "$T/fx/four.deb" debian-binary control.tar.gz data.tar.gz extra
cp "$T/fx/four.deb" "$T/run/four.deb"
fails "7 fourth member" four.deb four.deb

# ---- 8. A read-only deb, as an ordinary user (root writes anywhere, so it cannot show this).
if [ "$(id -u)" -eq 0 ]; then
  echo "skip 8 read-only: running as root"
else
  cp "$T/fx/good.deb" "$T/run/ro.deb"
  chmod 444 "$T/run/ro.deb"
  fails "8 read-only" ro.deb ro.deb
fi

if [ "$failed" -eq 0 ]; then echo "linux-deb-xz tests: all passed"; else echo "linux-deb-xz tests: $failed failed"; exit 1; fi
