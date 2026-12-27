# Render the canonical vector at each Windows icon scale.
$ErrorActionPreference="Stop"
Add-Type -AssemblyName PresentationCore
Add-Type -AssemblyName PresentationFramework
$assets=Join-Path $PSScriptRoot "../assets"
[xml]$mark=Get-Content "$assets/lunar.svg" -Raw
function Render-LunarAsset([int]$size,[bool]$welcome=$false) {
    $visual=[Windows.Media.DrawingVisual]::new()
    $dc=$visual.RenderOpen()
    $w=$size
    $h=$size
    if($welcome){
        $w=164;$h=314
        $dc.DrawRectangle([Windows.Media.Brushes]::Black,$null,[Windows.Rect]::new(0,0,$w,$h))
        $dc.PushTransform([Windows.Media.TranslateTransform]::new(($w-$size)/2,($h-$size)/2))
    }
    $dc.PushTransform([Windows.Media.ScaleTransform]::new($size/256,$size/256))
    foreach($item in $mark.svg.path){
        $brush=[Windows.Media.SolidColorBrush]::new([Windows.Media.ColorConverter]::ConvertFromString($item.fill))
        $dc.DrawGeometry($brush,$null,[Windows.Media.Geometry]::Parse($item.d))
    }
    $dc.Pop()
    if($welcome){$dc.Pop()}
    $dc.Close()
    $bmp=[Windows.Media.Imaging.RenderTargetBitmap]::new($w,$h,96,96,[Windows.Media.PixelFormats]::Pbgra32)
    $bmp.Render($visual)
    $encoder=[Windows.Media.Imaging.PngBitmapEncoder]::new()
    if($welcome){
        $encoder=[Windows.Media.Imaging.BmpBitmapEncoder]::new()
        $bmp=[Windows.Media.Imaging.FormatConvertedBitmap]::new($bmp,[Windows.Media.PixelFormats]::Bgr24,$null,0)
    }
    $encoder.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($bmp))
    $stream=[IO.MemoryStream]::new()
    $encoder.Save($stream)
    return ,$stream.ToArray()
}
$sizes=16,20,24,32,40,48,64,128,256
$stream=[IO.MemoryStream]::new()
$writer=[IO.BinaryWriter]::new($stream)
$writer.Write([int]65536)
$writer.Write([uint16]$sizes.Count)
$offset=6+$sizes.Count*16
$icons=@{}
foreach($n in $sizes){
    $icons[$n]=Render-LunarAsset $n
    $writer.Write([int](257*($n%256)))
    $writer.Write([uint16]1)
    $writer.Write([uint16]32)
    $writer.Write([int]$icons[$n].Length)
    $writer.Write([int]$offset)
    $offset+=$icons[$n].Length
}
foreach($n in $sizes){$writer.Write([byte[]]$icons[$n])}
[IO.File]::WriteAllBytes("$assets/cinema.ico",$stream.ToArray())
[IO.File]::WriteAllBytes("$assets/cinema.png",$icons[256])
[IO.File]::WriteAllBytes("$assets/lunar-welcome.bmp",(Render-LunarAsset 86 $true))
$writer.Dispose()
