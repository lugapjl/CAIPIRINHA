# Regenerate Windows, web and overlay assets from the approved artwork on Windows.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot
$source = [Drawing.Bitmap]::FromFile("$root/launcher/src/caipirinha-logo-round.png")
$sizes = 16,20,24,32,40,48,64,96,128,256
$images = @()
$overlay = [IO.MemoryStream]::new()
try {
    foreach ($size in $sizes) {
        $bitmap = [Drawing.Bitmap]::new($size,$size,[Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        $stream = [IO.MemoryStream]::new()
        try {
            $graphics.InterpolationMode = 'HighQualityBicubic'
            $graphics.PixelOffsetMode = 'HighQuality'
            $graphics.DrawImage($source,0,0,$size,$size)
            $bitmap.Save($stream,[Drawing.Imaging.ImageFormat]::Png)
            $images += ,$stream.ToArray()
            if ($size -in 16,24,32,48,64,96,128) {
                $rect = [Drawing.Rectangle]::new(0,0,$size,$size)
                $data = $bitmap.LockBits($rect,'ReadOnly','Format32bppArgb')
                try {
                    if ($data.Stride -ne 4*$size) { throw 'Unexpected row stride' }
                    $pixels = [byte[]]::new($size*$data.Stride)
                    [Runtime.InteropServices.Marshal]::Copy($data.Scan0,$pixels,0,$pixels.Length)
                    $overlay.Write($pixels,0,$pixels.Length)
                } finally { $bitmap.UnlockBits($data) }
            }
        } finally { $graphics.Dispose(); $bitmap.Dispose(); $stream.Dispose() }
    }
    [IO.File]::WriteAllBytes("$root/crates/larp-overlay/src/lime.bgra",$overlay.ToArray())
} finally { $source.Dispose(); $overlay.Dispose() }
[IO.File]::WriteAllBytes("$root/launcher/src-tauri/icons/icon.png",$images[-1])
[IO.File]::WriteAllBytes("$root/launcher/public/brand/icon.png",$images[-1])
$ico = [IO.BinaryWriter]::new([IO.File]::Create("$root/launcher/src-tauri/icons/icon.ico"))
try {
    $ico.Write([uint16]0)
    $ico.Write([uint16]1)
    $ico.Write([uint16]$sizes.Length)
    $offset = 6 + 16*$sizes.Length
    for ($i = 0; $i -lt $sizes.Length; $i++) {
        $edge = [byte]($sizes[$i] % 256)
        $ico.Write([byte[]]@($edge,$edge,0,0))
        $ico.Write([uint16]1)
        $ico.Write([uint16]32)
        $ico.Write([int]$images[$i].Length)
        $ico.Write([int]$offset)
        $offset += $images[$i].Length
    }
    foreach ($image in $images) { $ico.Write([byte[]]$image) }
} finally { $ico.Dispose() }
