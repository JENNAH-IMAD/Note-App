# Icônes de l'application à partir du logo de référence (docs\images\logo.png) :
# Android (mipmap), iPhone (AppIcon, sans transparence) et site (icône Apple, 512 px).
# Les petites tailles du PC et le logo dans les pages utilisent le tracé vectoriel (src\brand.rs).
#
#   .\scripts\icons.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$source = [System.Drawing.Bitmap]::FromFile((Join-Path $root 'docs\images\logo.png'))
# The rounded square inside the artwork, without its shadow (measured: 57 to 1194 of 1254).
$inset = [int][math]::Round($source.Width * 57 / 1254)
$side = [int][math]::Round($source.Width * 1138 / 1254)
$square = New-Object System.Drawing.Rectangle($inset, $inset, $side, $side)

function Save-Icon([string]$path, [int]$size, [switch]$Opaque, [switch]$Whole) {
    $bitmap = New-Object System.Drawing.Bitmap($size, $size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bitmap)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::HighQuality
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    # iOS rounds the corners itself and refuses transparency: the corners take the dark of the square.
    if ($Opaque) { $g.Clear([System.Drawing.Color]::FromArgb(255, 14, 14, 14)) } else { $g.Clear([System.Drawing.Color]::Transparent) }
    $to = New-Object System.Drawing.Rectangle(0, 0, $size, $size)
    $attributes = New-Object System.Drawing.Imaging.ImageAttributes
    $attributes.SetWrapMode([System.Drawing.Drawing2D.WrapMode]::TileFlipXY)
    if ($Whole) {
        $g.DrawImage($source, $to, 0, 0, $source.Width, $source.Height, [System.Drawing.GraphicsUnit]::Pixel, $attributes)
    } else {
        $g.DrawImage($source, $to, $square.X, $square.Y, $square.Width, $square.Height, [System.Drawing.GraphicsUnit]::Pixel, $attributes)
    }
    $g.Dispose()
    $null = New-Item -ItemType Directory -Force (Split-Path $path -Parent)
    $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bitmap.Dispose()
}

$res = Join-Path $root 'mobile\app\android\app\src\main\res'
foreach ($d in @(@('mdpi', 48), @('hdpi', 72), @('xhdpi', 96), @('xxhdpi', 144), @('xxxhdpi', 192))) {
    Save-Icon (Join-Path $res "mipmap-$($d[0])\ic_launcher.png") $d[1] -Whole
}
$ios = Join-Path $root 'mobile\app\ios\Runner\Assets.xcassets\AppIcon.appiconset'
Get-ChildItem $ios -Filter 'Icon-App-*.png' | ForEach-Object {
    if ($_.Name -match '^Icon-App-([\d.]+)x[\d.]+@(\d)x\.png$') {
        Save-Icon $_.FullName ([int][math]::Round([double]$Matches[1] * [int]$Matches[2])) -Opaque
    }
}
Save-Icon (Join-Path $root 'web\public\apple-touch-icon.png') 180 -Opaque
Save-Icon (Join-Path $root 'web\public\logo-512.png') 512 -Whole
$source.Dispose()
'Icônes écrites : Android, iPhone et site.'
