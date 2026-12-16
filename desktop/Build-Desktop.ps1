$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$outputRoot = Join-Path $projectRoot 'dist\SalariosDesktop'

Push-Location $projectRoot
try {
    node node_modules/vite-plus/bin/vp build
    if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación del frontend.' }

    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación del servidor.' }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $outputRoot | Out-Null
Copy-Item (Join-Path $projectRoot 'target\release\laravel-rust.exe') $outputRoot
Copy-Item (Join-Path $projectRoot 'target\release\salarios-desktop.exe') (Join-Path $outputRoot 'SalariosDesktop.exe')
foreach ($directory in @('public', 'resources', 'database')) {
    $sourceDirectory = Join-Path $projectRoot $directory
    $destinationDirectory = Join-Path $outputRoot $directory
    New-Item -ItemType Directory -Force -Path $destinationDirectory | Out-Null
    Copy-Item (Join-Path $sourceDirectory '*') $destinationDirectory -Recurse -Force
}
Copy-Item (Join-Path $projectRoot '.env.example') $outputRoot
Copy-Item (Join-Path $PSScriptRoot 'Start-Salarios.ps1') $outputRoot
Copy-Item (Join-Path $PSScriptRoot 'Start-Salarios.vbs') $outputRoot
Copy-Item (Join-Path $PSScriptRoot 'README.md') $outputRoot

Compress-Archive -Path (Join-Path $outputRoot '*') -DestinationPath (Join-Path $projectRoot 'dist\SalariosDesktop.zip') -Force
Write-Host "Paquete de escritorio creado en $outputRoot"
Write-Host "Archivo ZIP creado en $(Join-Path $projectRoot 'dist\SalariosDesktop.zip')"
