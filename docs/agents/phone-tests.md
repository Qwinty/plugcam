## Phone tests
- Test phone: OnePlus 11R (USB serial `834ee2d7`), runs a VPN so it does not announce `_adb-tls-connect` over mDNS. While on USB, drive it with `adb exec-out uiautomator dump /dev/tty` + `adb shell input tap`. QR pairing cannot be automated. Never unlock it (PIN): ask Maxim. Soak tests <= 5 min.
- UI screenshots and clicking: scripts/screenshots/README.md.
