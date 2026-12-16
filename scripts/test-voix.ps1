# Optional offline integration test. No microphone or network access.
Push-Location (Split-Path -Parent $PSScriptRoot)
$previous=$env:APPEL_SYNTHETIC_TEST
try {
$ErrorActionPreference="Stop"
$dir=New-Item -ItemType Directory -Path ("target/voix-"+[guid]::NewGuid().ToString("N"))
$voice=New-Object -ComObject SAPI.SpVoice
foreach ($v in @(@("Hortense","micro","Bonjour. Nous devons préparer la présentation du projet pour mardi matin."),@("David","pc","Good morning. The customer wants a delivery on Friday afternoon."))){
$voice.Voice=($voice.GetVoices() | Where-Object {$_.GetDescription().Contains($v[0])})
$stream=New-Object -ComObject SAPI.SpFileStream
$stream.Format.Type=18
$path=Join-Path $dir.FullName ("test."+$v[1]+".wav")
$stream.Open($path,3,$false)
$voice.AudioOutputStream=$stream
[void]$voice.Speak($v[2])
$stream.Close()
# SAPI writes a PCM fmt extension. Use the same 44-byte header as the recorder.
$bytes=[IO.File]::ReadAllBytes($path)
if ($bytes[16] -eq 18 -and [Text.Encoding]::ASCII.GetString($bytes,38,4) -eq 'data') {
 $bytes[16]=16
 [BitConverter]::GetBytes([int]($bytes.Length-10)).CopyTo($bytes,4)
 [Array]::Copy($bytes,38,$bytes,36,$bytes.Length-38)
 [byte[]]$bytes=$bytes[0..($bytes.Length-3)]
 [IO.File]::WriteAllBytes($path,$bytes)
}
}
$env:APPEL_SYNTHETIC_TEST=Join-Path $dir.FullName 'test.wav'
cargo test --release --offline --locked synthetic_split_whisper -- --ignored --nocapture
if ($LASTEXITCODE) {throw 'Echec de transcription des pistes synthetiques'}
} finally {
$env:APPEL_SYNTHETIC_TEST=$previous
Pop-Location
}
