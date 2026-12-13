# Generuje grafiki sklepu Microsoft Store: kafelki 1:1, plakat 9:16, okładka 1:1.
# Wymaga: store\AppIcon-300x300.png (źródło ikony)
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$srcPath = Join-Path $root "store\AppIcon-300x300.png"
$src = [System.Drawing.Image]::FromFile($srcPath)

function Save-Png($bmp, $name) {
    $bmp.Save((Join-Path $root "store\$name"), [System.Drawing.Imaging.ImageFormat]::Png)
    Write-Output "OK $name"
}

# --- kafelki 1:1 (przycinanie do kwadratu ze środka ikony) ---
foreach ($size in 300, 150, 71) {
    $bmp = New-Object System.Drawing.Bitmap($size, $size)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.DrawImage($src, 0, 0, $size, $size)
    $g.Dispose()
    Save-Png $bmp "tile-$size.png"
    $bmp.Dispose()
}

# --- plakat 9:16 (1440x2160) i okładka 1:1 (1080x1080) ---
function New-Poster($w, $h, $name) {
    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAlias

    # gradient fioletowo-niebieski (kolory logo GitSurf)
    $rect = New-Object System.Drawing.Rectangle(0, 0, $w, $h)
    $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect,
        [System.Drawing.Color]::FromArgb(124, 108, 246),   # #7c6cf6
        [System.Drawing.Color]::FromArgb(79, 140, 255),    # #4f8cff
        45)
    $g.FillRectangle($brush, $rect)
    $brush.Dispose()

    # ikona wyśrodkowana
    $iconSize = [int]($w * 0.42)
    $ix = [int](($w - $iconSize) / 2)
    $iy = [int](($h - $iconSize) / 2) - [int]($h * 0.08)
    $g.DrawImage($src, $ix, $iy, $iconSize, $iconSize)

    # tekst
    $fontTitle = New-Object System.Drawing.Font("Segoe UI", [int]($w * 0.055), [System.Drawing.FontStyle]::Bold)
    $fontSub   = New-Object System.Drawing.Font("Segoe UI", [int]($w * 0.028))
    $white = [System.Drawing.Brushes]::White
    $sf = New-Object System.Drawing.StringFormat
    $sf.Alignment = [System.Drawing.StringAlignment]::Center

    $titleRect = New-Object System.Drawing.RectangleF(0, ($iy + $iconSize + $h * 0.03), $w, $h * 0.1)
    $g.DrawString("GitSurf Browser", $fontTitle, $white, $titleRect, $sf)

    $subRect = New-Object System.Drawing.RectangleF(0, ($iy + $iconSize + $h * 0.13), $w, $h * 0.08)
    $g.DrawString("Przeglądarka · prywatność · Rust + WebView2", $fontSub, $white, $subRect, $sf)

    $fontTitle.Dispose(); $fontSub.Dispose(); $sf.Dispose()
    $g.Dispose()
    Save-Png $bmp $name
    $bmp.Dispose()
}

New-Poster 1440 2160 "poster-1440x2160.png"   # 9:16
New-Poster 1080 1080 "cover-1080x1080.png"   # 1:1

$src.Dispose()
Write-Output "DONE"
