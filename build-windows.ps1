# Builds the release exe and the Windows installer (dist\SoD2ModManager-<version>-Setup.exe).
# Needs: Rust (MSVC), Inno Setup 6.
# (No $ErrorActionPreference = 'Stop': Windows PowerShell treats cargo's progress on stderr as an error.)
Set-Location $PSScriptRoot

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
cargo build --release
if ($LASTEXITCODE) { throw 'cargo build failed' }

$inst = 'installer\windows'
if (-not (Test-Path "$inst\MicrosoftEdgeWebview2Setup.exe")) {
  Invoke-WebRequest 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile "$inst\MicrosoftEdgeWebview2Setup.exe"
}
foreach ($l in 'ChineseSimplified', 'ChineseTraditional') {
  if (-not (Test-Path "$inst\$l.isl")) {
    Invoke-WebRequest "https://raw.githubusercontent.com/jrsoftware/issrc/refs/heads/main/Files/Languages/$l.isl" -OutFile "$inst\$l.isl"
  }
}

$iscc = @("$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe") |
  Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 (ISCC.exe) not found: https://jrsoftware.org/isdl.php' }
& $iscc "/DAppVersion=$version" "$inst\SoD2ModManager.iss"
if ($LASTEXITCODE) { throw 'Inno Setup failed' }
Get-ChildItem dist\*.exe | ForEach-Object { '{0}  {1:N1} MB' -f $_.FullName, ($_.Length / 1MB) }
