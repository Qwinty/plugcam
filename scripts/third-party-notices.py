"""Writes THIRD_PARTY_NOTICES.md: bundled programs, then every Rust crate and npm package
that ends up in the Windows or Linux build, with its license. Run after changing dependencies:

    python scripts/third-party-notices.py
"""
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

HEADER = """# Third-party notices

Plugcam is licensed under the Apache License 2.0 (see [LICENSE](LICENSE)). It ships with or is
built from the following third-party software. The installer puts the full license texts of the
bundled programs in its `licenses` folder (Linux packages: `licenses` next to the program).

## Bundled programs

| Component | Version | License | Source |
| --- | --- | --- | --- |
| scrcpy-server (runs on the phone, pushed over adb) | 4.1 | Apache-2.0, © Genymobile, © Romain Vimont | https://github.com/Genymobile/scrcpy |
| adb, AdbWinApi.dll, AdbWinUsbApi.dll (Android SDK Platform-Tools) | latest at build time | Apache-2.0 and others, see `platform-tools-NOTICE.txt` | https://developer.android.com/tools/releases/platform-tools |
| Softcam (the virtual camera on Windows, forked as plugcam_cam.dll) | fork of 1.x | MIT, © 2020 tshino | https://github.com/tshino/softcam |
| OpenH264 (H.264 decoder on Linux, built from source into plugcam by the `openh264-sys2` crate) | 2.x | BSD-2-Clause, © Cisco Systems | https://github.com/cisco/openh264 |
| v4l2loopback (the virtual camera on Linux, a kernel module the user installs; not shipped) | n/a | GPL-2.0-or-later | https://github.com/v4l2loopback/v4l2loopback |

scrcpy-server includes a [Plugcam patch](scripts/scrcpy/zte-wide.patch) for ZTE camera enumeration, FPS metadata and zoom formatting. The Softcam fork changes the camera name, class ID and shared
memory names (see [vcam/PLUGCAM.md](vcam/PLUGCAM.md)). The Windows build bundles adb; the Linux
packages depend on the system's `adb` package instead.
"""


TARGETS = ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu"]


def rust_crates_for(target):
    # `cargo tree --target` evaluates target-specific features (unlike `cargo metadata --filter-platform`).
    tree = subprocess.check_output(
        ["cargo", "tree", "--manifest-path", str(ROOT / "src-tauri" / "Cargo.toml"),
         "--target", target, "-e", "normal", "--prefix", "none", "--format", "{p}"],
        text=True,
    )
    active = set()
    for line in tree.splitlines():
        parts = line.split()
        if len(parts) >= 2 and parts[1].startswith("v"):
            active.add((parts[0], parts[1][1:]))
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", target,
         "--manifest-path", str(ROOT / "src-tauri" / "Cargo.toml")]))
    rows = {}
    for p in meta["packages"]:
        key = (p["name"], p["version"])
        if key in active and p["name"] != "plugcam":
            rows[key] = (
                p["name"], p["version"], p.get("license") or "see crate", p.get("repository") or "")
    return rows


def rust_crates():
    rows = {}
    for target in TARGETS:
        rows.update(rust_crates_for(target))
    return sorted(rows.values(), key=lambda r: (r[0].lower(), r[1]))


def npm_packages():
    rows = []
    for name in ["svelte", "@tauri-apps/api", "@lucide/svelte"]:
        pkg = json.loads((ROOT / "node_modules" / name / "package.json").read_text(encoding="utf-8"))
        repo = pkg.get("repository")
        repo = repo.get("url") if isinstance(repo, dict) else repo
        rows.append((name, pkg["version"], pkg.get("license", ""), (repo or "").removeprefix("git+")))
    return rows


def table(rows):
    lines = ["| Package | Version | License | Repository |", "| --- | --- | --- | --- |"]
    lines += [f"| {n} | {v} | {l} | {r} |" for n, v, l, r in rows]
    return "\n".join(lines)


crates = rust_crates()
text = HEADER + f"""
## JavaScript packages in the window

{table(npm_packages())}

## Rust crates compiled into Plugcam on Windows or Linux ({len(crates)})

{table(crates)}
"""
(ROOT / "THIRD_PARTY_NOTICES.md").write_text(text, encoding="utf-8", newline="\n")
print(f"THIRD_PARTY_NOTICES.md: {len(crates)} crates")
