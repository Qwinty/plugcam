# Reproduce the bundled phone server from a local Genymobile/scrcpy checkout.
# Requires JDK 17, Android platform 36 and build-tools 35.0.0 on Windows.
param(
    [Parameter(Mandatory)][string]$Scrcpy,
    [string]$Sdk = "$env:LOCALAPPDATA\Android\Sdk"
)
$ErrorActionPreference = "Stop"
$revision = "2926c06c5dc3064ae6d8db706f1a98a37cfcf3f0" # v4.1
$work = Join-Path ([IO.Path]::GetTempPath()) ("plugcam-server-" + [guid]::NewGuid())
$tools = Join-Path $Sdk "build-tools\35.0.0"
$platform = Join-Path $Sdk "platforms\android-36"
$expected = Join-Path $PSScriptRoot "..\..\src-tauri\resources\scrcpy-server"

function Invoke-Checked {
    $program, $arguments = $args
    & $program @arguments
    if ($LASTEXITCODE) { throw "$program failed with exit code $LASTEXITCODE" }
}

New-Item -ItemType Directory $work | Out-Null
Invoke-Checked git -C $Scrcpy archive -o "$work\server.zip" $revision server
Expand-Archive "$work\server.zip" $work
Push-Location $work
try {
    Invoke-Checked git apply "$PSScriptRoot\zte-wide.patch"
    Set-Location server
    New-Item -ItemType Directory gen/com/genymobile/scrcpy,classes | Out-Null
    @"
package com.genymobile.scrcpy; public final class BuildConfig {public static final boolean DEBUG=false; public static final String VERSION_NAME="4.1";}
"@ | Set-Content gen/com/genymobile/scrcpy/BuildConfig.java -Encoding ascii
    $aidl = "$PWD\src\main\aidl"
    Invoke-Checked "$tools\aidl.exe" "-o$PWD\gen" "-I$aidl" "$aidl\android\content\IOnPrimaryClipChangedListener.aidl"
    Invoke-Checked "$tools\aidl.exe" "-o$PWD\gen" "-I$aidl" -p "$platform\framework.aidl" "$aidl\android\view\IDisplayWindowListener.aidl"
    Get-ChildItem src/main/java -Recurse -Filter *.java -Name |
        ForEach-Object { "src/main/java/$_".Replace('\','/') } | Set-Content sources.txt -Encoding ascii
    Invoke-Checked javac -encoding UTF-8 -bootclasspath "$platform\android.jar" -cp "$tools\core-lambda-stubs.jar;gen" -d classes -source 8 -target 8 '@sources.txt'
    Invoke-Checked jar cf classes.jar -C classes .
    Invoke-Checked "$tools\d8.bat" --classpath "$platform\android.jar" --output classes.zip classes.jar
    $actual = (Get-FileHash classes.zip).Hash
    Write-Output "$PWD\classes.zip SHA256 $actual"
    if ($actual -ne (Get-FileHash $expected).Hash) { throw 'Server differs from the bundled file' }
} finally {
    Pop-Location
}
