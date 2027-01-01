# Copia corrup a una carpeta propia y la añade al PATH de tu usuario. No necesita administrador.
#   powershell -ExecutionPolicy Bypass -File scripts/instalar.ps1            instala o actualiza lo compilado en target\release
#   powershell -ExecutionPolicy Bypass -File scripts/instalar.ps1 -Quitar    lo desinstala; conserva tus datos
param([switch]$Quitar)
$ErrorActionPreference = 'Stop'
$destino = Join-Path $env:LOCALAPPDATA 'Programs\corrup'
$archivos = 'corrup.exe', 'duckdb.dll', 'pdfium.dll'

# Se edita el valor sin expandir: así las entradas de otros programas como %USERPROFILE%\bin quedan como estaban.
$clave = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
$antes = [string]$clave.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
$tipo = if ($clave.GetValueNames() -contains 'Path') { $clave.GetValueKind('Path') } else { 'ExpandString' }
$esta = @($antes -split ';' | Where-Object { $_.TrimEnd('\') -eq $destino }).Count -gt 0
$nuevo = $antes
if ($Quitar) { $nuevo = ($antes -split ';' | Where-Object { $_.TrimEnd('\') -ne $destino }) -join ';' }
elseif (-not $esta) { $nuevo = if ($antes) { $antes.TrimEnd(';') + ';' + $destino } else { $destino } }

if (-not $Quitar) {
  $origen = Join-Path $PSScriptRoot '..\target\release'
  foreach ($a in $archivos) { if (-not (Test-Path (Join-Path $origen $a))) { throw "falta $a en target\release: ejecuta antes cargo build --release" } }
  New-Item -ItemType Directory -Force $destino | Out-Null
  Get-ChildItem $destino -Filter '*.viejo' | Remove-Item -ErrorAction SilentlyContinue
  foreach ($a in $archivos) {
    $f = Join-Path $destino $a
    # Windows no deja reemplazar un programa en uso (el servidor MCP), pero sí cambiarle el nombre.
    if (Test-Path $f) { Move-Item $f "$f.$([guid]::NewGuid().ToString('N')).viejo" }
    Copy-Item (Join-Path $origen $a) $f
  }
  Get-ChildItem $destino -Filter '*.viejo' | Remove-Item -ErrorAction SilentlyContinue
} elseif (Test-Path $destino) {
  foreach ($a in $archivos) { Remove-Item (Join-Path $destino $a) -ErrorAction SilentlyContinue }
}

if ($nuevo -ne $antes) {
  $clave.SetValue('Path', $nuevo, $tipo)
  # Escribir y borrar una variable cualquiera avisa a Windows de que el entorno cambió.
  [Environment]::SetEnvironmentVariable('CORRUP_AVISO', '1', 'User'); [Environment]::SetEnvironmentVariable('CORRUP_AVISO', $null, 'User')
}
$clave.Close()
if ($Quitar) { 'corrup desinstalado. Tus datos siguen en %LOCALAPPDATA%\corrup.' }
else { & (Join-Path $destino 'corrup.exe') --version; "Instalado en $destino. Abre una terminal nueva y escribe: corrup" }
