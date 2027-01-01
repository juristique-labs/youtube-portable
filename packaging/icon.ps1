# Original geometry for YouTube Portable, Apache-2.0. Run with PowerShell 7 on Windows.
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$sizes=16,20,24,32,40,48,64,96,128,256
$stream=[IO.MemoryStream]::new()
$writer=[IO.BinaryWriter]::new($stream)
$writer.Write([byte[]]@(0,0,1,0,$sizes.Count,0))
$offset=6+16*$sizes.Count
$images=foreach($size in $sizes){
    $bmp=[Drawing.Bitmap]::new($size,$size)
    $g=[Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode='AntiAlias'
    $g.ScaleTransform($size/100,$size/100)
    $shape=[Drawing.Drawing2D.GraphicsPath]::new()
    $shape.AddArc(2,2,40,40,180,90)
    $shape.AddArc(58,2,40,40,270,90)
    $shape.AddArc(58,58,40,40,0,90)
    $shape.AddArc(2,58,40,40,90,90)
    $shape.CloseFigure()
    $fill=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Point]::new(0,0),[Drawing.Point]::new(100,100),[Drawing.Color]::FromArgb(0,151,154),[Drawing.Color]::FromArgb(14,48,108))
    $g.FillPath($fill,$shape)
    $pen=[Drawing.Pen]::new([Drawing.Color]::White,10)
    $pen.StartCap=$pen.EndCap='Round'
    $pen.LineJoin='Round'
    $g.DrawLine($pen,50,22,50,60)
    $g.DrawLines($pen,[Drawing.Point[]]@([Drawing.Point]::new(30,43),[Drawing.Point]::new(50,63),[Drawing.Point]::new(70,43)))
    $g.DrawLine($pen,27,79,73,79)
    $buf=[IO.MemoryStream]::new()
    $bmp.Save($buf,[Drawing.Imaging.ImageFormat]::Png)
    $n=$size%256
    $writer.Write([byte[]]@($n,$n,0,0,1,0,32,0))
    $writer.Write([int]$buf.Length)
    $writer.Write([int]$offset)
    $offset+=$buf.Length
    ,$buf.ToArray()
    foreach($obj in $pen,$shape,$fill,$g,$bmp,$buf){$obj.Dispose()}
}
foreach($png in $images){$writer.Write([byte[]]$png)}
[IO.File]::WriteAllBytes("$PSScriptRoot\download.ico",$stream.ToArray())
$writer.Dispose()
$stream.Dispose()