# Builds the virtual camera DLLs into vcam\dist\bin with the newest installed MSVC toolset:
#   plugcam_cam.dll (x64 and Win32)  DirectShow camera
#   plugcam_mf.dll (x64)             Windows 11 Media Foundation camera source (vcam\mf)
# If a DLL is loaded by some app (browsers enumerate cameras, the Frame Server keeps the Media
# Foundation source), the old file is renamed to *.old so the new one can take its place.
#
#   .\scripts\vcam-build.ps1          # build everything
#   .\scripts\vcam-build.ps1 -Test    # also build and run vcam\mf\tests\test_abi.cpp
param([switch]$Test)
$ErrorActionPreference = 'Stop'
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vs = & $vswhere -latest -products * -requires Microsoft.Component.MSBuild -property installationPath
$msbuild = "$vs\MSBuild\Current\Bin\MSBuild.exe"
$vcam = Join-Path $PSScriptRoot '..\vcam' | Resolve-Path

# The projects pin v143 (VS 2022, as on CI). Use whatever toolset this machine has instead.
$toolset = (Get-ChildItem "$vs\MSBuild\Microsoft\VC\*\Platforms\x64\PlatformToolsets\*" -Directory |
    Where-Object Name -match '^v\d+$' | Sort-Object Name | Select-Object -Last 1).Name
if (-not $toolset) { throw "no MSVC platform toolset found under $vs" }

function Move-AsideIfLocked([string]$dll) {
    if (Test-Path $dll) {
        try { [IO.File]::Open($dll, 'Open', 'ReadWrite', 'None').Close() }
        catch { Remove-Item "$dll.old" -ErrorAction SilentlyContinue; Move-Item $dll "$dll.old" }
    }
}

function Invoke-MsBuild([string]$project, [string]$platform, [string[]]$extra = @()) {
    & $msbuild $project /p:Configuration=Release /p:Platform=$platform /p:PlatformToolset=$toolset @extra /m /v:minimal /nologo
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}

foreach ($platform in 'x64', 'Win32') {
    Move-AsideIfLocked "$vcam\dist\bin\$platform\plugcam_cam.dll"
    Invoke-MsBuild "$vcam\softcam.sln" $platform '/t:softcam'
}

Move-AsideIfLocked "$vcam\dist\bin\x64\plugcam_mf.dll"
Invoke-MsBuild "$vcam\mf\plugcam_mf.vcxproj" 'x64'

if ($Test) {
    Invoke-MsBuild "$vcam\mf\tests\test_abi.vcxproj" 'x64'
    & "$vcam\dist\test\test_abi.exe"
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
