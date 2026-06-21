Add-Type -AssemblyName System.Drawing

function New-SimpleIcon {
    param(
        [int]$Size = 32,
        [string]$OutputPath
    )
    
    $bitmap = New-Object System.Drawing.Bitmap($Size, $Size)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    
    $graphics.SmoothingMode = 'AntiAlias'
    $graphics.Clear([System.Drawing.Color]::Transparent)
    
    $gradientBrush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        [System.Drawing.Point]::new(0, 0),
        [System.Drawing.Point]::new($Size, $Size),
        [System.Drawing.Color]::FromArgb(59, 130, 246),
        [System.Drawing.Color]::FromArgb(139, 92, 246)
    )
    
    $rect = New-Object System.Drawing.Rectangle(0, 0, $Size, $Size)
    $graphics.FillEllipse($gradientBrush, $rect)
    
    $fontSize = [int]($Size * 0.5)
    $font = New-Object System.Drawing.Font("Segoe UI Emoji", $fontSize, [System.Drawing.FontStyle]::Regular)
    $text = "🎮"
    
    $stringFormat = New-Object System.Drawing.StringFormat
    $stringFormat.Alignment = 'Center'
    $stringFormat.LineAlignment = 'Center'
    
    $graphics.DrawString($text, $font, [System.Drawing.Brushes]::White, $rect, $stringFormat)
    
    $bitmap.Save($OutputPath, [System.Drawing.Imaging.ImageFormat]::Png)
    
    $graphics.Dispose()
    $bitmap.Dispose()
    $gradientBrush.Dispose()
}

$iconDir = "src-tauri\icons"

if (-not (Test-Path $iconDir)) {
    New-Item -ItemType Directory -Path $iconDir -Force | Out-Null
}

Write-Host "Generating icons..."

New-SimpleIcon -Size 32 -OutputPath "$iconDir\32x32.png"
New-SimpleIcon -Size 128 -OutputPath "$iconDir\128x128.png"
New-SimpleIcon -Size 256 -OutputPath "$iconDir\128x128@2x.png"

Write-Host "Icons generated successfully!"
Write-Host "Note: For production, please use proper icon files (ico/icns)."
