param([Parameter(Mandatory=$true)][string]$PbfPath)
$ErrorActionPreference = 'Stop'
if (-not (Test-Path $PbfPath)) { throw "Missing OSM PBF: $PbfPath" }
$resolved = (Resolve-Path $PbfPath).Path
$dir = Split-Path $resolved -Parent
$file = Split-Path $resolved -Leaf
$base = [System.IO.Path]::GetFileNameWithoutExtension([System.IO.Path]::GetFileNameWithoutExtension($file))

docker run --rm -v "${dir}:/data" osrm/osrm-backend:v5.27.1 osrm-extract -p /opt/car.lua "/data/$file"
docker run --rm -v "${dir}:/data" osrm/osrm-backend:v5.27.1 osrm-partition "/data/$base.osrm"
docker run --rm -v "${dir}:/data" osrm/osrm-backend:v5.27.1 osrm-customize "/data/$base.osrm"

Copy-Item "$dir/$base.osrm" "$dir/region.osrm" -Force
Get-ChildItem "$dir/$base.osrm.*" | ForEach-Object {
  Copy-Item $_.FullName ($_.FullName.Replace("$base.osrm", 'region.osrm')) -Force
}
Write-Host 'Built routing-data/region.osrm and companion files.'
