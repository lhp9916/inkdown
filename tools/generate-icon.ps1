Add-Type -AssemblyName System.Drawing

$projectRoot = Split-Path -Parent $PSScriptRoot
$svgPath = Join-Path $projectRoot "src-tauri\icons\icon.svg"
$pngPath = Join-Path $projectRoot "src-tauri\icons\icon.png"
$icoPath = Join-Path $projectRoot "src-tauri\icons\icon.ico"

$svg = [xml](Get-Content -LiteralPath $svgPath -Raw)
$svg.svg.width = "512"
$svg.svg.height = "512"
$svgMarkup = $svg.OuterXml

$size = 512
$bitmap = New-Object System.Drawing.Bitmap($size, $size)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality

$backgroundPath = New-Object System.Drawing.Drawing2D.GraphicsPath
$radius = 118
$backgroundPath.AddArc(0, 0, $radius, $radius, 180, 90)
$backgroundPath.AddArc($size - $radius, 0, $radius, $radius, 270, 90)
$backgroundPath.AddArc($size - $radius, $size - $radius, $radius, $radius, 0, 90)
$backgroundPath.AddArc(0, $size - $radius, $radius, $radius, 90, 90)
$backgroundPath.CloseFigure()

$rect = New-Object System.Drawing.Rectangle(0, 0, $size, $size)
$backgroundColors = @(
    [System.Drawing.Color]::FromArgb(255, 79, 70, 229),
    [System.Drawing.Color]::FromArgb(15, 23, 42)
)
$backgroundPositions = @(0.0, 1.0)
$backgroundBlend = New-Object System.Drawing.Drawing2D.ColorBlend
$backgroundBlend.Colors = $backgroundColors
$backgroundBlend.Positions = $backgroundPositions
$backgroundBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($rect, $backgroundColors[0], $backgroundColors[1], 45)
$backgroundBrush.InterpolationColors = $backgroundBlend
$graphics.FillPath($backgroundBrush, $backgroundPath)

$highlightPath = New-Object System.Drawing.Drawing2D.GraphicsPath
$highlightPath.AddEllipse(58, 62, 396, 396)
$highlightBrush = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(24, 255, 255, 255))
$graphics.FillPath($highlightBrush, $highlightPath)

$inkPath = New-Object System.Drawing.Drawing2D.GraphicsPath
$inkPath.AddBezier(256, 92, 172, 92, 124, 170, 124, 240)
$inkPath.AddBezier(124, 307, 166, 354, 216, 371, 256, 371)
$inkPath.AddBezier(256, 371, 296, 371, 346, 354, 388, 307)
$inkPath.AddBezier(388, 307, 388, 227, 340, 92, 256, 92)
$inkPath.CloseFigure()

$inkRect = New-Object System.Drawing.Rectangle(134, 100, 255, 247)
$inkColors = @(
    [System.Drawing.Color]::FromArgb(246, 248, 255),
    [System.Drawing.Color]::FromArgb(199, 210, 254)
)
$inkBlend = New-Object System.Drawing.Drawing2D.ColorBlend
$inkBlend.Colors = $inkColors
$inkBlend.Positions = @(0.0, 1.0)
$inkBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush($inkRect, $inkColors[0], $inkColors[1], 90)
$inkBrush.InterpolationColors = $inkBlend
$graphics.FillPath($inkBrush, $inkPath)

$pen = New-Object System.Drawing.Pen([System.Drawing.Color]::FromArgb(28, 35, 60), 15)
$pen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
$pen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
$graphics.DrawLine($pen, 191, 284, 321, 284)
$graphics.DrawLine($pen, 212, 318, 300, 318)

$graphics.Dispose()
$bitmap.Save($pngPath, [System.Drawing.Imaging.ImageFormat]::Png)

$image = [System.Drawing.Image]::FromFile($pngPath)
$icon = [System.Drawing.Icon]::FromHandle($image.GetHicon())
$stream = [System.IO.File]::Create($icoPath)
$icon.Save($stream)
$stream.Close()
$icon.Dispose()
$image.Dispose()
$bitmap.Dispose()
