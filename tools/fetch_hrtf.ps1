# Downloads the measured ear filters (SADIE II, subject D1) into data/.
# Source: https://zenodo.org/records/12092466, licence Apache 2.0.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$url = 'https://zenodo.org/api/records/12092466/files/D1_HRIR_SOFA.zip/content'
$expected = '4850c1eb8e63e2d4f605edcdb4d5c883'
$data = Join-Path (Split-Path $PSScriptRoot -Parent) 'data'
$zip = Join-Path $data 'D1_HRIR_SOFA.zip'
$target = Join-Path $data 'sadie_d1'

New-Item -ItemType Directory -Force $data | Out-Null
if (-not (Test-Path $zip)) {
    Write-Output 'Downloading 38 MB...'
    Invoke-WebRequest -Uri $url -OutFile $zip -UseBasicParsing
}
$actual = (Get-FileHash $zip -Algorithm MD5).Hash.ToLower()
if ($actual -ne $expected) {
    throw "Checksum mismatch: expected $expected, got $actual. Delete $zip and run this again."
}
Expand-Archive -Path $zip -DestinationPath $target -Force
Get-ChildItem $target -Recurse -Filter *.sofa | ForEach-Object { Write-Output $_.FullName }
