# Writes the updater manifests attached to every release: the version, its notes and, per target,
# the download URL and signature. Without -Out, writes identical JSON to:
#   latest.json                  legacy clients (<= v0.4.0) and fallback
#   latest-windows.json          Windows installed builds
#   latest-windows-portable.json Windows portable ZIP builds
#   latest-linux.json            Linux builds (notification only)
# Platform keys inside each manifest:
#   windows-x86_64            the installer (installed copies)
#   windows-x86_64-portable   the portable zip (see portable.ps1)
#
#   .\scripts\update-manifest.ps1 -Tag v0.2.0 [-BaseUrl http://127.0.0.1:8000] [-Out latest.json]
param(
    [Parameter(Mandatory)][string]$Tag,
    [string]$BaseUrl = "https://github.com/Qwinty/plugcam/releases/download/$Tag",
    [string]$Out
)
$ErrorActionPreference = 'Stop'
$root = Join-Path $PSScriptRoot '..' | Resolve-Path
$bundle = "$root\src-tauri\target\release\bundle"

function Entry($file) {
    if (-not (Test-Path "$file.sig")) { throw "$file.sig is missing: build with TAURI_SIGNING_PRIVATE_KEY set" }
    @{ url = "$BaseUrl/$([uri]::EscapeDataString((Split-Path $file -Leaf)))"; signature = (Get-Content "$file.sig" -Raw).Trim() }
}

# By version: the bundle folder keeps the installers of earlier builds too.
$version = $Tag.TrimStart('v')
$installer = Get-Item "$bundle\nsis\Plugcam_${version}_x64-setup.exe" -ErrorAction SilentlyContinue
$portable = Get-Item "$bundle\portable\Plugcam_${version}_x64-portable.zip" -ErrorAction SilentlyContinue
if (-not $installer -or -not $portable) { throw "build the $version installer and portable zip first" }

$notesFile = "$root\docs\releases\$Tag.md"
$manifest = [ordered]@{
    version   = $version
    notes     = if (Test-Path $notesFile) { Get-Content $notesFile -Raw -Encoding utf8 } else { '' }
    pub_date  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    platforms = [ordered]@{
        'windows-x86_64'          = Entry $installer.FullName
        'windows-x86_64-portable' = Entry $portable.FullName
    }
}
$json = $manifest | ConvertTo-Json -Depth 5
$targets = if ($Out) {
    @($Out)
} else {
    @(
        "$bundle\latest.json"
        "$bundle\latest-windows.json"
        "$bundle\latest-windows-portable.json"
        "$bundle\latest-linux.json"
    )
}
$utf8NoBom = [Text.UTF8Encoding]::new($false)
foreach ($path in $targets) {
    [IO.File]::WriteAllText($path, $json, $utf8NoBom)
    Write-Host "manifest: $path"
}
