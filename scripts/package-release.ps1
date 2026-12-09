# Archi-X - Empaquetado de release portable
# Ejecutar tras: cargo build --release
param(
    [string]$ProjectDir = "C:\Users\elalc\OneDrive\organizador-escritorio",
    [string]$Version = "1.0.0"
)

$BuildDir = Join-Path $ProjectDir "target\release"
$OutDir = Join-Path $ProjectDir "dist"
$ExeName = "archi-x.exe"

if (-not (Test-Path $OutputDir)) { New-Item -ItemType Directory -Path $OutDir | Out-Null }
if (-not (Test-Path (Join-Path $BuildDir $ExeName))) {
    Write-Error "No se encontro $ExeName en $BuildDir. Compila primero: cargo build --release"
    exit 1
}

$stage = Join-Path $OutDir "archi-x-$Version-win64"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Path $stage | Out-Null

# Binario
Copy-Item (Join-Path $BuildDir $ExeName) -Destination $stage

# Documentacion
Copy-Item (Join-Path $ProjectDir "README.md") -Destination $stage -ErrorAction SilentlyContinue
Copy-Item (Join-Path $ProjectDir "LICENSE") -Destination $stage -ErrorAction SilentlyContinue

# Lanzador de conveniencia
@"
@echo off
start "" "%~dp0$ExeName"
"@ | Set-Content (Join-Path $stage "Archi-X.bat")

# ZIP
$zip = Join-Path $OutDir "archi-x-$Version-win64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip

# Limpieza
Remove-Item -Recurse -Force $stage

Write-Host "Release creado: $zip"