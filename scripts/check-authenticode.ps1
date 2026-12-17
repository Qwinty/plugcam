# Verifies Authenticode signatures produced by SignPath.
# - release-signing requires a chain-trusted Valid signature with an RFC 3161 timestamp
#   (OID 1.3.6.1.4.1.311.3.3.1 carrying id-ct-TSTInfo 1.2.840.113549.1.9.16.1.4), rejecting
#   legacy Authenticode countersignatures (1.2.840.113549.1.9.6).
# - test-signing accepts SignPath's self-signed test certificate (untrusted root) while still
#   rejecting unsigned files, hash mismatches, unsupported formats, and missing certificates.
#
#   .\scripts\check-authenticode.ps1 -Policy test-signing -Paths path1, path2
param(
    [Parameter(Mandatory)][string[]]$Paths,
    [ValidateSet('release-signing', 'test-signing')][string]$Policy = 'release-signing'
)
$ErrorActionPreference = 'Stop'

if (-not ('PlugcamWinCrypt' -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

public static class PlugcamWinCrypt {
    public const int CERT_QUERY_OBJECT_FILE = 1;
    public const int CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED = 1024;
    public const int CERT_QUERY_FORMAT_FLAG_BINARY = 2;
    public const int CMSG_ENCODED_MESSAGE = 29;

    [DllImport("crypt32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    public static extern bool CryptQueryObject(
        int dwObjectType,
        string pvObject,
        int dwExpectedContentTypeFlags,
        int dwExpectedFormatTypeFlags,
        int dwFlags,
        out int pdwMsgAndCertEncodingType,
        out int pdwContentType,
        out int pdwFormatType,
        out IntPtr phCertStore,
        out IntPtr phMsg,
        out IntPtr ppvContext);

    [DllImport("crypt32.dll", SetLastError = true)]
    public static extern bool CryptMsgGetParam(
        IntPtr hCryptMsg,
        int dwParamType,
        int dwIndex,
        byte[] pvData,
        ref int pcbData);

    [DllImport("crypt32.dll", SetLastError = true)]
    public static extern bool CryptMsgClose(IntPtr hCryptMsg);

    [DllImport("crypt32.dll", SetLastError = true)]
    public static extern bool CertCloseStore(IntPtr hCertStore, int dwFlags);
}
"@
}

function Test-CmsHasRfc3161Timestamp([System.Security.Cryptography.Pkcs.SignedCms]$Cms) {
    foreach ($signerInfo in $Cms.SignerInfos) {
        foreach ($attr in $signerInfo.UnsignedAttributes) {
            if ($attr.Oid.Value -eq '1.3.6.1.4.1.311.3.3.1') {
                foreach ($val in $attr.Values) {
                    $tsCms = [System.Security.Cryptography.Pkcs.SignedCms]::new()
                    $tsCms.Decode($val.RawData)
                    if ($tsCms.ContentInfo.ContentType.Value -eq '1.2.840.113549.1.9.16.1.4' -and $tsCms.SignerInfos.Count -ge 1) {
                        return $true
                    }
                }
            } elseif ($attr.Oid.Value -eq '1.3.6.1.4.1.311.2.4.1') {
                foreach ($val in $attr.Values) {
                    $nestedCms = [System.Security.Cryptography.Pkcs.SignedCms]::new()
                    $nestedCms.Decode($val.RawData)
                    if (Test-CmsHasRfc3161Timestamp $nestedCms) {
                        return $true
                    }
                }
            }
        }
    }
    return $false
}

function Test-FileHasRfc3161Timestamp([string]$FullPath) {
    $enc = 0
    $contentType = 0
    $formatType = 0
    $certStore = [IntPtr]::Zero
    $msg = [IntPtr]::Zero
    $ctx = [IntPtr]::Zero
    $ok = [PlugcamWinCrypt]::CryptQueryObject(
        [PlugcamWinCrypt]::CERT_QUERY_OBJECT_FILE,
        $FullPath,
        [PlugcamWinCrypt]::CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
        [PlugcamWinCrypt]::CERT_QUERY_FORMAT_FLAG_BINARY,
        0,
        [ref]$enc,
        [ref]$contentType,
        [ref]$formatType,
        [ref]$certStore,
        [ref]$msg,
        [ref]$ctx
    )
    if (-not $ok -or $msg -eq [IntPtr]::Zero) {
        return $false
    }
    try {
        $size = 0
        if (-not [PlugcamWinCrypt]::CryptMsgGetParam($msg, [PlugcamWinCrypt]::CMSG_ENCODED_MESSAGE, 0, $null, [ref]$size) -or $size -le 0) {
            return $false
        }
        $bytes = New-Object byte[] $size
        if (-not [PlugcamWinCrypt]::CryptMsgGetParam($msg, [PlugcamWinCrypt]::CMSG_ENCODED_MESSAGE, 0, $bytes, [ref]$size)) {
            return $false
        }
        $cms = [System.Security.Cryptography.Pkcs.SignedCms]::new()
        $cms.Decode($bytes)
        return (Test-CmsHasRfc3161Timestamp $cms)
    } finally {
        if ($msg -ne [IntPtr]::Zero) { [void][PlugcamWinCrypt]::CryptMsgClose($msg) }
        if ($certStore -ne [IntPtr]::Zero) { [void][PlugcamWinCrypt]::CertCloseStore($certStore, 0) }
    }
}

foreach ($path in $Paths) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "File not found for Authenticode check: $path"
    }
    $fullPath = (Resolve-Path -LiteralPath $path).Path
    $sig = Get-AuthenticodeSignature -LiteralPath $fullPath
    $subject = if ($sig.SignerCertificate) { $sig.SignerCertificate.Subject } else { '<none>' }
    $tsa = if ($sig.TimeStamperCertificate) { $sig.TimeStamperCertificate.Subject } else { '<none>' }
    Write-Host ("Authenticode [{0}] {1}: Status={2} Signer={3} Timestamp={4}" -f $Policy, $path, $sig.Status, $subject, $tsa)

    if ($Policy -eq 'release-signing') {
        if ($sig.Status -ne 'Valid') {
            throw "Release signature invalid for ${path}: $($sig.Status) ($($sig.StatusMessage))"
        }
        if (-not $sig.SignerCertificate) {
            throw "Release signature missing SignerCertificate for $path"
        }
        if (-not $sig.TimeStamperCertificate) {
            throw "Release signature missing RFC 3161 timestamp for $path"
        }
        if (-not (Test-FileHasRfc3161Timestamp $fullPath)) {
            throw "Release signature for ${path} lacks an RFC 3161 timestamp (OID 1.3.6.1.4.1.311.3.3.1 / id-ct-TSTInfo)"
        }
    } else {
        if ($sig.Status -notin @('Valid', 'UnknownError')) {
            throw "Test signature failed for ${path}: $($sig.Status) ($($sig.StatusMessage))"
        }
        if (-not $sig.SignerCertificate) {
            throw "Test signature missing SignerCertificate for $path"
        }
    }
}
