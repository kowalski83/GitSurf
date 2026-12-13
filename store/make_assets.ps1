# Generuje assety Microsoft Store: AppIcon 300x300 + screenshoty 1920x1080.
Add-Type -AssemblyName System.Drawing
$root = Split-Path -Parent $PSScriptRoot
$src  = Join-Path $root 'msix\assets'
$out  = $PSScriptRoot

function Resize-Png($srcPath,$dstPath,$w,$h){
  $img=[System.Drawing.Image]::FromFile($srcPath)
  $bmp=New-Object System.Drawing.Bitmap($w,$h)
  $g=[System.Drawing.Graphics]::FromImage($bmp)
  $g.InterpolationMode=[System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
  $g.DrawImage($img,0,0,$w,$h)
  $bmp.Save($dstPath,[System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose();$bmp.Dispose();$img.Dispose()
}

# --- App icon 300x300 (Microsoft Store „App icon") ---
Resize-Png (Join-Path $src 'Square310x310Logo.png') (Join-Path $out 'AppIcon-300x300.png') 300 300
# StoreLogo 50x50 już istnieje w msix/assets — kopiujemy do store/
Copy-Item (Join-Path $src 'StoreLogo.png') (Join-Path $out 'StoreLogo-50x50.png') -Force

# --- Screenshoty ---
$logo=[System.Drawing.Image]::FromFile((Join-Path $src 'Square310x310Logo.png'))
$fontUI=New-Object System.Drawing.Font('Segoe UI',22,[System.Drawing.FontStyle]::Regular)
$fontUIB=New-Object System.Drawing.Font('Segoe UI',30,[System.Drawing.FontStyle]::Bold)
$fontBig=New-Object System.Drawing.Font('Segoe UI',64,[System.Drawing.FontStyle]::Bold)
$fontSub=New-Object System.Drawing.Font('Segoe UI',30,[System.Drawing.FontStyle]::Regular)
$fontSmall=New-Object System.Drawing.Font('Segoe UI',18,[System.Drawing.FontStyle]::Regular)
$white=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(232,234,242))
$muted=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(139,147,167))
$accent=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(124,108,246))
$accent2=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(79,140,255))
$bg=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(11,13,20))
$panelBg=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(18,21,31))
$cardBg=New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(21,25,39))
$line=New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255,255,255,28),1)
$line2=New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(255,255,255,40),1)

function RR($g,$x,$y,$w,$h,$r,$brush,$pen){
  $p=New-Object System.Drawing.Drawing2D.GraphicsPath
  $d=$r*2
  $p.AddArc($x,$y,$d,$d,180,90);$p.AddArc($x+$w-$d,$y,$d,$d,270,90)
  $p.AddArc($x+$w-$d,$y+$h-$d,$d,$d,0,90);$p.AddArc($x,$y+$h-$d,$d,$d,90,90)
  $p.CloseFigure()
  if($brush){$g.FillPath($brush,$p)}
  if($pen){$g.DrawPath($pen,$p)}
  $p.Dispose()
}
function Txt($g,$s,$x,$y,$font,$brush){$g.DrawString($s,$font,$brush,$x,$y)}

function New-Shot($name,$title,$sub,$drawContent){
  $bmp=New-Object System.Drawing.Bitmap(1920,1080)
  $g=[System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode=[System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
  $g.TextRenderingHint=[System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
  $g.Clear([System.Drawing.Color]::FromArgb(11,13,20))
  # --- mock browser chrome ---
  $g.FillRectangle($panelBg,0,0,1920,64)                       # pasek górny
  $g.DrawImage($logo,24,12,40,40)                              # logo
  Txt $g 'GitSurf' 76 22 $fontUIB $white
  # karty
  $g.FillRectangle($cardBg,320,14,180,36); RR $g 320 14 180 36 8 $cardBg $line2
  Txt $g 'GitHub' 340 20 $fontSmall $white
  $g.FillRectangle($cardBg,512,14,220,36); RR $g 512 14 220 36 8 $accent2 $null
  Txt $g 'youtube.com' 532 20 $fontSmall $white
  # pasek adresu
  RR $g 760 14 700 36 18 $cardBg $line2
  Txt $g 'https://example.com' 790 20 $fontSmall $muted
  # --- lewy panel ---
  $g.FillRectangle($panelBg,0,64,240,1016)
  $g.DrawLine($line,240,64,240,1080)
  $items=@('Video Detector','Downloads','History','Bookmarks','Passwords','GitSurf Shield','Settings')
  $y=100
  foreach($it in $items){
    if($it -eq $title.Split(' ')[0] -or ($title -like '*Shield*' -and $it -eq 'GitSurf Shield')){
      RR $g 12 $y 216 40 10 $accent $null
      Txt $g $it 28 ($y+8) $fontSmall $white
    }else{
      Txt $g $it 28 ($y+8) $fontSmall $muted
    }
    $y+=56
  }
  # --- treść ---
  & $drawContent $g
  # --- nagłówek marketingowy ---
  Txt $g $title 300 120 $fontBig $white
  Txt $g $sub 300 210 $fontSub $muted
  # --- stopka ---
  $g.DrawImage($logo,24,1024,32,32)
  Txt $g 'GitSurf Browser — Rust + WebView2' 70 1030 $fontSmall $muted
  $bmp.Save((Join-Path $out $name),[System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose();$bmp.Dispose()
}

# 1) Shield
New-Shot 'screenshot-1-shield.png' 'Block ads & trackers' 'GitSurf Shield — cosmetic + network filters, popup blocker' {
  param($g)
  RR $g 300 300 640 420 16 $cardBg $line
  Txt $g 'GitSurf Shield' 340 340 $fontUIB $white
  Txt $g 'Protection: ON' 340 400 $fontUI $accent2
  $y=470
  foreach($r in @('EasyList Cosmetic','Fanboy Annoyances','EasyPrivacy','Peter Lowe Ads')){
    RR $g 340 $y 560 56 10 $panelBg $line
    Txt $g $r 360 ($y+14) $fontSmall $white
    Txt $g '12 480 rules' 800 ($y+14) $fontSmall $muted
    $y+=72
  }
  RR $g 300 780 1320 220 16 $cardBg $line
  Txt $g 'Blocked this session' 340 820 $fontUIB $white
  Txt $g 'popups: 47   requests: 1 203   trackers: 89' 340 890 $fontSub $muted
}

# 2) Video Detector
New-Shot 'screenshot-2-video.png' 'Find & download videos' 'Video Detector — MP4, WebM, HLS, DASH, MSE in real time' {
  param($g)
  $rows=@(
    @('MP4','https://cdn.example.com/movie-1080p.mp4','1.2 GB'),
    @('HLS','https://video.example.com/playlist.m3u8','—'),
    @('DASH','https://cdn.example.com/manifest.mpd','860 MB'),
    @('WebM','https://cdn.example.com/clip.webm','240 MB')
  )
  $y=300
  foreach($r in $rows){
    RR $g 300 $y 1320 110 14 $cardBg $line
    RR $g 330 ($y+30) 70 50 8 $accent $null
    Txt $g $r[0] 348 ($y+42) $fontSmall $white
    Txt $g $r[1] 430 ($y+42) $fontSmall $muted
    Txt $g $r[2] 1500 ($y+42) $fontSmall $white
    $y+=140
  }
  RR $g 300 880 1320 120 14 $panelBg $line
  Txt $g 'Detected on page load — copy URL or download directly' 340 920 $fontSmall $muted
}

# 3) Downloads + passwords
New-Shot 'screenshot-3-downloads.png' 'Downloads & passwords' 'Download manager with pause/resume + DPAPI-encrypted password vault' {
  param($g)
  RR $g 300 300 640 500 16 $cardBg $line
  Txt $g 'Downloads' 340 340 $fontUIB $white
  $y=410
  foreach($r in @(@('setup.exe','84%','running'),@('movie.mp4','100%','done'),@('doc.pdf','paused','paused'))){
    RR $g 340 $y 560 80 10 $panelBg $line
    Txt $g $r[0] 360 ($y+16) $fontSmall $white
    Txt $g $r[2] 800 ($y+16) $fontSmall $muted
    $y+=110
  }
  RR $g 980 300 640 500 16 $cardBg $line
  Txt $g 'Password manager' 1020 340 $fontUIB $white
  $y=410
  foreach($r in @('github.com','google.com','netflix.com')){
    RR $g 1020 $y 560 80 10 $panelBg $line
    Txt $g $r 1040 ($y+16) $fontSmall $white
    Txt $g '••••••••' 1400 ($y+16) $fontSmall $muted
    $y+=110
  }
}

$logo.Dispose();$fontUI.Dispose();$fontUIB.Dispose();$fontBig.Dispose();$fontSub.Dispose();$fontSmall.Dispose()
$white.Dispose();$muted.Dispose();$accent.Dispose();$accent2.Dispose();$bg.Dispose();$panelBg.Dispose();$cardBg.Dispose();$line.Dispose();$line2.Dispose()
Write-Host 'DONE'
Get-ChildItem $out -File | Select-Object Name,Length
