# Generuje assets\icon.ico — wiele rozmiarów (16..256), format ICO/BMP.
Add-Type -AssemblyName System.Drawing

function Render-Logo([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.Clear([System.Drawing.Color]::Transparent)
    $u = $size / 256.0  # skala jednostkowa
    $rect = New-Object System.Drawing.Rectangle ([int](6*$u)), ([int](6*$u)), ([int](244*$u)), ([int](244*$u))
    $radius = [int](52*$u)
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $radius * 2
    $path.AddArc($rect.X, $rect.Y, $d, $d, 180, 90)
    $path.AddArc($rect.Right - $d, $rect.Y, $d, $d, 270, 90)
    $path.AddArc($rect.Right - $d, $rect.Bottom - $d, $d, $d, 0, 90)
    $path.AddArc($rect.X, $rect.Bottom - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect,
        [System.Drawing.Color]::FromArgb(124,108,246),
        [System.Drawing.Color]::FromArgb(79,140,255), 45)
    $g.FillPath($brush, $path)
    $penW = [Math]::Max(1, [int](20*$u))
    $pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::White), $penW
    $pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawBezier($pen,
        [single](70*$u), [single](160*$u),
        [single](95*$u), [single](95*$u),
        [single](135*$u), [single](195*$u),
        [single](185*$u), [single](115*$u))
    $dot = [int](26*$u)
    $g.FillEllipse([System.Drawing.Brushes]::White,
        [int](196*$u), [int](44*$u), $dot, $dot)
    $g.Dispose()
    return $bmp
}

function Bitmap-To-IcoEntry($bmp) {
    $w = $bmp.Width; $h = $bmp.Height
    # Kopiuj piksele (Format32bppArgb)
    $bmp2 = New-Object System.Drawing.Bitmap $w, $h, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g2 = [System.Drawing.Graphics]::FromImage($bmp2)
    $g2.DrawImage($bmp, 0, 0, $w, $h)
    $g2.Dispose()
    $rect = New-Object System.Drawing.Rectangle 0, 0, $w, $h
    $data = $bmp2.LockBits($rect, [System.Drawing.Imaging.ImageLockMode]::ReadOnly, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb))
    $stride = $data.Stride
    $bytes = New-Object byte[] ($stride * $h)
    [System.Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $bytes.Length)
    $bmp2.UnlockBits($data)
    $bmp2.Dispose()

    # XOR: BGRA, wiersze od dołu, padding do 4B
    $rowSize = (($w * 4 + 3) -band -4)
    $xor = New-Object byte[] ($rowSize * $h)
    for ($y = 0; $y -lt $h; $y++) {
        $srcY = $h - 1 - $y  # odwrócenie pionowe
        for ($x = 0; $x -lt $w; $x++) {
            $si = $srcY * $stride + $x * 4
            $di = $y * $rowSize + $x * 4
            # BGRA -> BGRA (Format32bppArgb to B,G,R,A w pamięci)
            $xor[$di]   = $bytes[$si]      # B
            $xor[$di+1] = $bytes[$si+1]    # G
            $xor[$di+2] = $bytes[$si+2]    # R
            $xor[$di+3] = $bytes[$si+3]    # A
        }
    }
    # AND mask: 1bpp, wiersze od dołu, padding do 4B
    $andRow = [Math]::Ceiling($w / 32.0) * 4
    $and = New-Object byte[] ($andRow * $h)  # same 0 = nieprzezroczyste

    # BITMAPINFOHEADER (40B)
    $ms = New-Object System.IO.MemoryStream
    $bw = New-Object System.IO.BinaryWriter $ms
    $bw.Write([uint32]40)          # biSize
    $bw.Write([int32]$w)           # biWidth
    $bw.Write([int32]($h * 2))     # biHeight (XOR+AND)
    $bw.Write([uint16]1)           # biPlanes
    $bw.Write([uint16]32)          # biBitCount
    $bw.Write([uint32]0)           # biCompression (BI_RGB)
    $bw.Write([uint32]($xor.Length + $and.Length)) # biSizeImage
    $bw.Write([int32]0); $bw.Write([int32]0)       # ppm
    $bw.Write([uint32]0); $bw.Write([uint32]0)     # colors, important
    $bw.Write($xor); $bw.Write($and)
    $bw.Flush()
    return $ms.ToArray()
}

$sizes = @(16, 24, 32, 48, 64, 128, 256)
$entries = @()
foreach ($s in $sizes) {
    $bmp = Render-Logo $s
    $icoData = [byte[]](Bitmap-To-IcoEntry $bmp)
    Write-Host "size=$s icoLen=$($icoData.Length) type=$($icoData.GetType().FullName)"
    $bmp.Dispose()
    $entries += [pscustomobject]@{ Size = $s; Data = $icoData }
}

# ICONDIR + ICONDIRENTRY
$out = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter $out
$bw.Write([uint16]0)   # reserved
$bw.Write([uint16]1)   # type = icon
$bw.Write([uint16]$entries.Count)
$offset = 6 + 16 * $entries.Count
foreach ($e in $entries) {
    $s = $e.Size; $data = $e.Data
    $bw.Write([byte]($s -band 0xFF))   # width (256 -> 0)
    $bw.Write([byte]($s -band 0xFF))   # height
    $bw.Write([byte]0)                 # colors
    $bw.Write([byte]0)                 # reserved
    $bw.Write([uint16]1)               # planes
    $bw.Write([uint16]32)              # bitcount
    $bw.Write([uint32]$data.Length)
    $bw.Write([uint32]$offset)
    $offset += $data.Length
}
foreach ($e in $entries) { $bw.Write($e.Data) }
$bw.Flush()
[System.IO.File]::WriteAllBytes("$PWD\assets\icon.ico", $out.ToArray())
$bw.Dispose(); $out.Dispose()
Get-Item assets\icon.ico | Select-Object Length
