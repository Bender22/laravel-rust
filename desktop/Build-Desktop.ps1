param([string]$OutputName = 'SalariosDesktop')

$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot
$outputRoot = Join-Path $projectRoot "dist\$OutputName"

Push-Location $projectRoot
try {
    node node_modules/vite-plus/bin/vpr build
    if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación del frontend.' }

    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación del servidor.' }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force -Path $outputRoot | Out-Null
Copy-Item (Join-Path $projectRoot 'target\release\laravel-rust.exe') $outputRoot
Copy-Item (Join-Path $projectRoot 'target\release\salarios-desktop.exe') (Join-Path $outputRoot 'SalariosDesktop.exe')
foreach ($obsoleteLauncher in @('Start-Salarios.ps1', 'Start-Salarios.vbs')) {
    Remove-Item -LiteralPath (Join-Path $outputRoot $obsoleteLauncher) -Force -ErrorAction SilentlyContinue
}
foreach ($directory in @('public', 'resources', 'database')) {
    $sourceDirectory = Join-Path $projectRoot $directory
    $destinationDirectory = Join-Path $outputRoot $directory
    New-Item -ItemType Directory -Force -Path $destinationDirectory | Out-Null
    Copy-Item (Join-Path $sourceDirectory '*') $destinationDirectory -Recurse -Force
}
Copy-Item (Join-Path $projectRoot '.env.example') $outputRoot
Copy-Item (Join-Path $PSScriptRoot 'README.md') $outputRoot
Set-Content -Path (Join-Path $outputRoot 'desktop-build-id.txt') -Value ([DateTime]::UtcNow.ToString('yyyyMMddHHmmssfff')) -Encoding ASCII
$migrationId = (Get-ChildItem (Join-Path $projectRoot 'database\migrations') -File | Sort-Object Name | ForEach-Object {
    "$($_.Name)=$((Get-FileHash $_.FullName -Algorithm SHA256).Hash)"
}) -join "`n"
Set-Content -Path (Join-Path $outputRoot 'desktop-migrations-id.txt') -Value $migrationId -Encoding ASCII

$archivePath = Join-Path $projectRoot 'dist\SalariosDesktop.zip'
$archiveCreated = $false
for ($attempt = 0; $attempt -lt 3 -and -not $archiveCreated; $attempt++) {
    try {
        Compress-Archive -Path (Join-Path $outputRoot '*') -DestinationPath $archivePath -Force
        $archiveCreated = $true
    } catch {
        if ($attempt -eq 2) { throw }
        Start-Sleep -Seconds 2
    }
}
Write-Host "Paquete de escritorio creado en $outputRoot"
Write-Host "Archivo ZIP creado en $archivePath"
