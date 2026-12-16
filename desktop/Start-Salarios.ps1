$ErrorActionPreference = 'Stop'

$installRoot = if (Test-Path (Join-Path $PSScriptRoot 'public')) {
    $PSScriptRoot
} else {
    Split-Path -Parent $PSScriptRoot
}
foreach ($requiredDirectory in @('public', 'resources', 'database')) {
    if (-not (Test-Path (Join-Path $installRoot $requiredDirectory))) {
        throw "No se encuentra '$requiredDirectory' junto al paquete. Extrae todo el contenido de SalariosDesktop.zip en una carpeta y vuelve a iniciar SalariosDesktop.exe."
    }
}
$dataRoot = Join-Path $env:LOCALAPPDATA 'SalariosDesktop'
$runtimeRoot = Join-Path $dataRoot 'runtime'
$storageRoot = Join-Path $runtimeRoot 'storage'
$storageAppRoot = Join-Path $storageRoot 'app'
New-Item -ItemType Directory -Force -Path $runtimeRoot, $storageRoot, $storageAppRoot | Out-Null

foreach ($directory in @('public', 'resources', 'database')) {
    Copy-Item -Path (Join-Path $installRoot $directory) -Destination $runtimeRoot -Recurse -Force
}
Copy-Item -Path (Join-Path $installRoot 'laravel-rust.exe') -Destination $runtimeRoot -Force
if (Test-Path (Join-Path $installRoot '.env.example')) {
    Copy-Item (Join-Path $installRoot '.env.example') (Join-Path $runtimeRoot '.env') -Force
}

$appKeyPath = Join-Path $storageRoot 'app\desktop-key'
if (-not (Test-Path $appKeyPath)) {
    $keyBytes = [byte[]]::new(32)
    $random = [System.Security.Cryptography.RandomNumberGenerator]::Create()
    try {
        $random.GetBytes($keyBytes)
    } finally {
        $random.Dispose()
    }
    [System.IO.File]::WriteAllText($appKeyPath, 'base64:' + [Convert]::ToBase64String($keyBytes))
}

$listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, 0)
$listener.Start()
$port = ([System.Net.IPEndPoint]$listener.LocalEndpoint).Port
$listener.Stop()

$env:APP_BASE_PATH = $runtimeRoot
$env:APP_NAME = 'Salarios'
$env:APP_ENV = 'production'
$env:APP_DEBUG = 'false'
$env:DESKTOP_MODE = 'true'
$env:APP_KEY = (Get-Content $appKeyPath -Raw).Trim()
$env:APP_URL = "http://127.0.0.1:$port"
$env:DB_CONNECTION = 'sqlite'
$env:DATABASE_URL = 'sqlite://storage/app/database.sqlite?mode=rwc'
$env:SQLITE_DATABASE_URL = $env:DATABASE_URL
$env:SERVER_HOST = '127.0.0.1'
$env:SERVER_PORT = [string]$port

$exePath = Join-Path $runtimeRoot 'laravel-rust.exe'
$logPath = Join-Path $storageRoot 'app\desktop-server.log'
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $logPath) | Out-Null

Push-Location $runtimeRoot
try {
    $migrationErrorLog = Join-Path $storageRoot 'app\desktop-migration-error.log'
    $migration = Start-Process -FilePath $exePath -ArgumentList @('migrate', '--force') -WorkingDirectory $runtimeRoot -PassThru -Wait -WindowStyle Hidden -RedirectStandardOutput $logPath -RedirectStandardError $migrationErrorLog
    if ($migration.ExitCode -ne 0) {
        throw "No se pudieron aplicar las migraciones. Revisa $logPath y $migrationErrorLog"
    }

    $server = Start-Process -FilePath $exePath -WorkingDirectory $runtimeRoot -PassThru -WindowStyle Hidden -RedirectStandardOutput $logPath -RedirectStandardError (Join-Path $storageRoot 'app\desktop-server-error.log')
} finally {
    Pop-Location
}

$url = $env:APP_URL
$ready = $false
for ($attempt = 0; $attempt -lt 60; $attempt++) {
    if ($server.HasExited) {
        throw "El servidor local se cerró. Revisa $logPath"
    }
    try {
        Invoke-WebRequest -Uri "$url/up" -TimeoutSec 1 -UseBasicParsing | Out-Null
        $ready = $true
        break
    } catch {
        Start-Sleep -Milliseconds 500
    }
}
if (-not $ready) {
    Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
    throw "El servidor no respondió. Revisa $logPath"
}

$browserProfile = Join-Path $dataRoot 'browser-profile'
$edgeDefaultProfile = Join-Path $browserProfile 'Default'
$preferencesPath = Join-Path $edgeDefaultProfile 'Preferences'
New-Item -ItemType Directory -Force -Path $edgeDefaultProfile | Out-Null

if (Test-Path $preferencesPath) {
    $preferences = Get-Content $preferencesPath -Raw | ConvertFrom-Json
} else {
    $preferences = [pscustomobject]@{}
}
if (-not $preferences.PSObject.Properties['profile']) {
    $preferences | Add-Member -NotePropertyName profile -NotePropertyValue ([pscustomobject]@{})
}
if (-not $preferences.profile.PSObject.Properties['default_content_setting_values']) {
    $preferences.profile | Add-Member -NotePropertyName default_content_setting_values -NotePropertyValue ([pscustomobject]@{})
}
if (-not $preferences.PSObject.Properties['autofill']) {
    $preferences | Add-Member -NotePropertyName autofill -NotePropertyValue ([pscustomobject]@{})
}
$preferences | Add-Member -Force -NotePropertyName credentials_enable_service -NotePropertyValue $false
$preferences.profile | Add-Member -Force -NotePropertyName password_manager_enabled -NotePropertyValue $false
$preferences.profile.default_content_setting_values | Add-Member -Force -NotePropertyName notifications -NotePropertyValue 2
$preferences.autofill | Add-Member -Force -NotePropertyName profile_enabled -NotePropertyValue $false
$preferences.autofill | Add-Member -Force -NotePropertyName credit_card_enabled -NotePropertyValue $false
$preferences | ConvertTo-Json -Depth 100 | Set-Content -Path $preferencesPath -Encoding UTF8

$edgePaths = @(
    (Join-Path $env:ProgramFiles 'Microsoft\Edge\Application\msedge.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'Microsoft\Edge\Application\msedge.exe')
)
$edge = $edgePaths | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $edge) {
    Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
    throw 'Microsoft Edge no está instalado; hace falta para abrir la ventana de escritorio.'
}

$quotedProfile = '--user-data-dir="' + $browserProfile + '"'
$browser = Start-Process -FilePath $edge -ArgumentList @('--app=' + $url, $quotedProfile, '--no-first-run', '--no-default-browser-check', '--disable-sync', '--disable-features=PasswordManagerOnboarding') -PassThru
Wait-Process -Id $browser.Id -ErrorAction SilentlyContinue
Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
