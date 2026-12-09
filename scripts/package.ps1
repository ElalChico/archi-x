# Script para crear el instalador de Organizador de Escritorio
# Ejecutar desde PowerShell

param(
    [string]$BuildDir = "C:\Users\elalc\OneDrive\organizador-escritorio\target\release",
    [string]$OutputDir = "C:\Users\elalc\OneDrive\organizador-escritorio\dist"
)

# Crear directorio de salida
if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir | Out-Null
}

# Verificar que el ejecutable existe
$exePath = Join-Path $BuildDir "organizador-escritorio.exe"
if (-not (Test-Path $exePath)) {
    Write-Error "No se encontró el ejecutable en $exePath"
    exit 1
}

# Crear directorio temporal para el instalador
$tempDir = Join-Path $OutputDir "installer_temp"
if (Test-Path $tempDir) {
    Remove-Item -Recurse -Force $tempDir
}
New-Item -ItemType Directory -Path $tempDir | Out-Null

# Copiar ejecutable
Copy-Item $exePath -Destination $tempDir

# Crear README para el instalador
$readme = @"
Organizador de Escritorio v0.1.0
================================

Un gestor de archivos nativo escrito en Rust con eframe/egui.

Características:
- Indexación de archivos con detección automática de temas
- Detección de duplicados por hash Blake3
- Vista tipo escritorio con iconos grandes
- Clasificación automática por categorías y temas
- Protección de carpetas del sistema
- Copia de seguridad detectada automáticamente

Instrucciones de uso:
1. Ejecutar organizador-escritorio.exe
2. Hacer clic en 📂 > Reescanear para indexar
3. Usar la barra de búsqueda para encontrar archivos
4. Arrastrar archivos a las carpetas correspondientes

Copyright (c) 2026 elalc
"@

Set-Content -Path (Join-Path $tempDir "README.txt") -Value $readme

# Crear el instalador ZIP
$zipPath = Join-Path $OutputDir "organizador-escritorio-0.1.0-win64.zip"
if (Test-Path $zipPath) {
    Remove-Item $zipPath -Force
}

Compress-Archive -Path (Join-Path $tempDir "*") -DestinationPath $zipPath -Force

# Limpiar
Remove-Item -Recurse -Force $tempDir

Write-Host "Instalador creado: $zipPath"