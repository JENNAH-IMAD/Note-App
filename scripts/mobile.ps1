# Builds the Android app (NoteAI.apk) from mobile\app with Flutter.
# The iPhone app (.ipa) is built on a Mac: see mobile\app\README.md.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$app = Join-Path $root 'mobile\app'
# Several Flutter SDKs can be installed: take the newest (the app needs 3.50 or later).
$sdks = @(Join-Path $env:LOCALAPPDATA 'flutter')
$sdks += Get-Command flutter.bat -All -ErrorAction SilentlyContinue | ForEach-Object { Split-Path (Split-Path $_.Source) }
$flutter = $sdks | Select-Object -Unique | Where-Object { Test-Path (Join-Path $_ 'bin\flutter.bat') } | Sort-Object -Descending {
    $info = Join-Path $_ 'bin\cache\flutter.version.json'
    if (Test-Path $info) { [version]((Get-Content $info -Raw | ConvertFrom-Json).frameworkVersion -replace '[^0-9.].*$') } else { [version]'0.0' }
} | Select-Object -First 1
if (-not $flutter) { throw 'Flutter introuvable : installe le SDK Flutter.' }
$flutter = Join-Path $flutter 'bin\flutter.bat'
Write-Output "Flutter : $flutter"

# Same key for every build, outside the repository, so updates install over
# the previous version. Back up this folder: without it, a new install is needed.
$keys = Join-Path $env:USERPROFILE '.appel-studio\android'
$store = Join-Path $keys 'appel-studio.jks'
$pass = Join-Path $keys 'mot-de-passe.txt'
if (-not (Test-Path $store)) {
    $null = New-Item -ItemType Directory -Force $keys
    $bytes = New-Object byte[] 24
    [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($bytes)
    [IO.File]::WriteAllText($pass, ([Convert]::ToBase64String($bytes) -replace '[+/=]', 'x'))
    $secret = Get-Content $pass -Raw
    & keytool -genkeypair -keystore $store -alias appel -keyalg RSA -keysize 3072 -validity 10000 `
        -storepass $secret -keypass $secret -dname 'CN=Appel Studio'
    if ($LASTEXITCODE) { throw 'Création de la clé impossible' }
}
$secret = (Get-Content $pass -Raw).Trim()
# Ignored by git (android/.gitignore).
@"
storeFile=$($store -replace '\\', '/')
storePassword=$secret
keyAlias=appel
keyPassword=$secret
"@ | Set-Content -Encoding ascii (Join-Path $app 'android\key.properties')

Push-Location $app
try {
    # Phones only, 64 bits: the on-device model (LiteRT-LM) exists for arm64 alone,
    # and Android 11 phones are 64 bits. Other ABIs would add native libraries
    # (Whisper, FFmpeg) to every download for nothing.
    # Flutter writes warnings on stderr; Windows PowerShell 5.1 would stop on them
    # under "Stop". The exit code decides.
    $ErrorActionPreference = 'Continue'
    & $flutter build apk --release --target-platform android-arm64 2>&1 | ForEach-Object { "$_" }
    $code = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    if ($code) { throw 'Compilation Android échouée' }
} finally { Pop-Location }
$apk = Join-Path $app 'build\app\outputs\flutter-apk\app-release.apk'
Copy-Item $apk (Join-Path $root 'NoteAI.apk') -Force
"APK prête : $(Join-Path $root 'NoteAI.apk') ($([math]::Round((Get-Item $apk).Length / 1MB, 1)) Mo)"
