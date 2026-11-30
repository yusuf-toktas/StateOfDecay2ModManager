# Writes <folder>\SHA256SUMS.txt for every release file under <folder> (sha256sum format, bare
# file names as on the GitHub release page). Check with: sha256sum -c SHA256SUMS.txt
param([Parameter(Mandatory)][string]$Folder)
$files = Get-ChildItem $Folder -Recurse -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | Sort-Object Name
$lines = $files | ForEach-Object { '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name }
[IO.File]::WriteAllText((Join-Path (Resolve-Path $Folder) 'SHA256SUMS.txt'), (($lines -join "`n") + "`n"))
$lines
