# Descarga los motores nativos (DuckDB y PDFium) y verifica su SHA-256 antes de usarlos.
$ErrorActionPreference = 'Stop'
$vendor = Join-Path $PSScriptRoot '..\vendor'
$motores = @(
  @{ nombre='duckdb'; archivo='duckdb.dll'
     url='https://github.com/duckdb/duckdb/releases/download/v2.0.1/duckdb-shared-libs-windows-amd64.tar.gz'
     sha='d51f23831423b82418ee1d5bae324484f9fbe4a2c2424fa5b6be3392453c62ce' },
  @{ nombre='pdfium'; archivo='bin\pdfium.dll'
     url='https://github.com/bblanchon/pdfium-binaries/releases/download/chromium%2F8230/pdfium-win-x64.tgz'
     sha='87e9e231c61305fb571cd18e2fa19f9d95a2f3604bd2214a82153da9bfaebdfa' }
)
foreach ($m in $motores) {
  $dir = Join-Path $vendor $m.nombre
  if (Test-Path (Join-Path $dir $m.archivo)) { "$($m.nombre): ya instalado"; continue }
  New-Item -ItemType Directory -Force $dir | Out-Null
  $tgz = Join-Path $dir 'descarga.tgz'
  Invoke-WebRequest $m.url -OutFile $tgz
  $real = (Get-FileHash $tgz -Algorithm SHA256).Hash.ToLower()
  if ($real -ne $m.sha) { Remove-Item $tgz; throw "$($m.nombre): SHA-256 inesperado ($real)" }
  & "$env:SystemRoot\System32\tar.exe" -xzf $tgz -C $dir
  Remove-Item $tgz
  "$($m.nombre): instalado y verificado"
}
