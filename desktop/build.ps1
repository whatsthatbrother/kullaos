# Builds desktop\KullaBox.exe with the C# compiler that ships with Windows (.NET Framework 4); nothing is downloaded.
$ErrorActionPreference = 'Stop'
$here = Split-Path -Parent $MyInvocation.MyCommand.Path
Add-Type -AssemblyName System.Drawing

# icon: the orange KullaBox tower on a rounded tile (256 px PNG inside an .ico)
$bmp = New-Object System.Drawing.Bitmap 256, 256
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$rect = New-Object System.Drawing.Rectangle 8, 8, 240, 240
$path = New-Object System.Drawing.Drawing2D.GraphicsPath
$d = 104
$path.AddArc(8, 8, $d, $d, 180, 90); $path.AddArc(248 - $d, 8, $d, $d, 270, 90)
$path.AddArc(248 - $d, 248 - $d, $d, $d, 0, 90); $path.AddArc(8, 248 - $d, $d, $d, 90, 90); $path.CloseFigure()
$br = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, ([System.Drawing.Color]::FromArgb(255, 154, 82)), ([System.Drawing.Color]::FromArgb(214, 88, 20)), 45.0
$g.FillPath($br, $path)
$w = [System.Drawing.Brushes]::White
$g.FillRectangle($w, 78, 64, 100, 22)      # battlements
$g.FillRectangle($w, 92, 86, 72, 110)      # tower
$o = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(230, 110, 40))
$g.FillRectangle($o, 116, 140, 24, 56)     # door
$g.FillRectangle($o, 100, 64, 14, 10); $g.FillRectangle($o, 142, 64, 14, 10)
$g.Dispose()
$ms = New-Object System.IO.MemoryStream
$bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
$png = $ms.ToArray()
$ico = New-Object System.IO.MemoryStream
$bw = New-Object System.IO.BinaryWriter $ico
$bw.Write([UInt16]0); $bw.Write([UInt16]1); $bw.Write([UInt16]1)
$bw.Write([Byte]0); $bw.Write([Byte]0); $bw.Write([Byte]0); $bw.Write([Byte]0)
$bw.Write([UInt16]1); $bw.Write([UInt16]32); $bw.Write([UInt32]$png.Length); $bw.Write([UInt32]22)
$bw.Write($png); $bw.Flush()
[System.IO.File]::WriteAllBytes("$here\KullaBox.ico", $ico.ToArray())

$csc = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
& $csc /nologo /target:winexe /optimize+ "/win32icon:$here\KullaBox.ico" "/out:$here\KullaBox.exe" `
  /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:System.Core.dll "$here\KullaBox.cs"
if ($LASTEXITCODE -ne 0) { throw "csc failed" }
Write-Output "built $here\KullaBox.exe"
