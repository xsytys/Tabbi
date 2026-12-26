# Rasterize the Tabbi mark from ui/tabbi.svg into Windows icon resources.
Add-Type -AssemblyName System.Drawing
$path = Join-Path $PSScriptRoot '../crates/gui/tabbi.ico'
$blocks = [Collections.Generic.List[byte[]]]::new()
foreach ($n in 16,24,32,48,64,128,256) {
  $b=[Drawing.Bitmap]::new($n,$n)
  $g=[Drawing.Graphics]::FromImage($b)
  $g.SmoothingMode='AntiAlias'
  $g.ScaleTransform($n/40,$n/40)
  $p=[Drawing.Drawing2D.GraphicsPath]::new()
  $p.AddArc(0,0,24,24,180,90)
  $p.AddArc(16,0,24,24,270,90)
  $p.AddArc(16,16,24,24,0,90)
  $p.AddArc(0,16,24,24,90,90)
  $p.CloseFigure()
  $brush=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Point]::new(0,0),[Drawing.Point]::new(40,40),[Drawing.Color]::FromArgb(132,105,255),[Drawing.Color]::FromArgb(68,48,214))
  $g.FillPath($brush,$p)
  $points= [Drawing.Point[]]@('8,15','11,9','33,9','30,15','23,15','17,28','10,32','11,26','16,15')
  $g.FillPolygon([Drawing.Brushes]::White,$points)
  $dot=[Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(199,188,255))
  $g.FillEllipse($dot,22.5,23.5,7,7)
  $ms=[IO.MemoryStream]::new()
  $b.Save($ms,[Drawing.Imaging.ImageFormat]::Png)
  $blocks.Add($ms.ToArray())
  $ms.Dispose(); $g.Dispose(); $b.Dispose(); $p.Dispose(); $dot.Dispose(); $brush.Dispose()
}
$writer=[IO.BinaryWriter]::new([IO.File]::Create($path))
try {
 $writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]7)
 $offset=118; $i=0
 foreach ($n in 16,24,32,48,64,128,0) {
   $writer.Write([byte]$n); $writer.Write([byte]$n); $writer.Write([uint16]0)
   $writer.Write([uint16]1); $writer.Write([uint16]32)
   $writer.Write([int]$blocks[$i].Length); $writer.Write([int]$offset)
   $offset+=$blocks[$i].Length; $i++
 }
 foreach ($block in $blocks) { $writer.Write($block) }
} finally { $writer.Dispose() }
