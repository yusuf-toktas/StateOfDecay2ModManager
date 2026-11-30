# Builds the Linux packages from Windows inside Docker (Docker Desktop must be running).
# Output: dist\*.deb, dist\*.rpm, dist\*.AppImage
# (No $ErrorActionPreference = 'Stop': Windows PowerShell treats docker's progress on stderr as an error.)
Set-Location $PSScriptRoot
$docker = (Get-Command docker -ErrorAction SilentlyContinue).Source
if (-not $docker) { $docker = 'C:\Program Files\Docker\Docker\resources\bin\docker.exe' }
& $docker build -t sod2mm-linux-build installer\linux
if ($LASTEXITCODE) { throw 'docker build failed' }
# named volumes keep the cargo cache and Linux build output between runs
& $docker run --rm -v "${PWD}:/src" -v sod2mm-cargo:/root/.cargo/registry -v sod2mm-target:/target sod2mm-linux-build
if ($LASTEXITCODE) { throw 'Linux build failed' }
