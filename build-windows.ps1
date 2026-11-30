# Builds the release exe, the Windows installer and a portable zip into dist\<version>\windows
# and updates dist\<version>\SHA256SUMS.txt. Needs Rust (MSVC) and Inno Setup 6.
# Official releases are built (and signed) by .github/workflows/release.yml; this script makes the
# same, unsigned files locally. -Exe <path> packages an already built (e.g. signed) exe instead.
# (No $ErrorActionPreference = 'Stop': Windows PowerShell treats cargo's progress on stderr as an error.)
param([string]$Exe)
Set-Location $PSScriptRoot

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
if (-not $Exe) {
  cargo build --release --locked
  if ($LASTEXITCODE) { throw 'cargo build failed' }
  $Exe = 'target\release\sod2-mod-manager.exe'
}
$Exe = (Resolve-Path $Exe).Path

$inst = 'installer\windows'
# Microsoft's WebView2 bootstrapper (official link); bundled only with a valid Microsoft signature
$wv = "$inst\MicrosoftEdgeWebview2Setup.exe"
if (-not (Test-Path $wv)) { Invoke-WebRequest 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $wv }
$sig = Get-AuthenticodeSignature $wv
if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch '^CN=Microsoft Corporation,') {
  Remove-Item $wv
  throw "WebView2 bootstrapper rejected: signature $($sig.Status), signer $($sig.SignerCertificate.Subject)"
}

# Chinese installer texts (not shipped with Inno Setup), pinned to an issrc commit and checked by hash
$issrc = '6ef32198ef1f7b7b375cd4b6b90896c2a58eb4c2'
$isl = @{
  ChineseSimplified  = 'E0B0B350E2245F3C5E65586DFE43D574F6E7F06F2261149ABA284954B3FC9A8D'
  ChineseTraditional = '031684FC769259291FD563338B5ABE20B7753C88AB5A2976B83A80788DEB8455'
}
foreach ($l in $isl.Keys) {
  $f = "$inst\$l.isl"
  if (-not (Test-Path $f)) { Invoke-WebRequest "https://raw.githubusercontent.com/jrsoftware/issrc/$issrc/Files/Languages/$l.isl" -OutFile $f }
  if ((Get-FileHash $f -Algorithm SHA256).Hash -ne $isl[$l]) { Remove-Item $f; throw "$l.isl doesn't match its pinned SHA-256" }
}

$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") |
  Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 (ISCC.exe) not found: https://jrsoftware.org/isdl.php' }

$out = "dist\$version\windows"
New-Item -ItemType Directory -Force $out | Out-Null
& $iscc "/DAppVersion=$version" "/DAppExeSource=$Exe" "/O$out" "$inst\SoD2ModManager.iss"
if ($LASTEXITCODE) { throw 'Inno Setup failed' }

# portable: the same exe without installer (needs the WebView2 runtime, built into Windows 11)
$stage = Join-Path ([IO.Path]::GetTempPath()) "sod2mm-portable-$version"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $Exe, LICENSE, THIRD_PARTY_NOTICES.md, PRIVACY.md $stage
$zip = "$out\SoD2ModManager-$version-portable-x64.zip"
Remove-Item $zip -ErrorAction SilentlyContinue
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Remove-Item $stage -Recurse -Force

& "$PSScriptRoot\installer\checksums.ps1" "dist\$version"
Get-ChildItem $out | ForEach-Object { '{0}  {1:N1} MB' -f $_.FullName, ($_.Length / 1MB) }
