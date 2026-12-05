# Dessine l'icone de TrumpTrumpGo et l'enregistre dans assets\icone.ico (plusieurs tailles).
Add-Type -AssemblyName System.Drawing

function New-ImagePng([int]$Taille) {
    $image = New-Object System.Drawing.Bitmap($Taille, $Taille)
    $g = [System.Drawing.Graphics]::FromImage($image)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.ScaleTransform($Taille / 256.0, $Taille / 256.0)

    # Fond : carre arrondi en degrade
    $fond = New-Object System.Drawing.Drawing2D.GraphicsPath
    $fond.AddArc(8, 8, 112, 112, 180, 90)
    $fond.AddArc(136, 8, 112, 112, 270, 90)
    $fond.AddArc(136, 136, 112, 112, 0, 90)
    $fond.AddArc(8, 136, 112, 112, 90, 90)
    $fond.CloseFigure()
    $degrade = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        (New-Object System.Drawing.Point(0, 0)), (New-Object System.Drawing.Point(256, 256)),
        [System.Drawing.Color]::FromArgb(255, 255, 138, 61), [System.Drawing.Color]::FromArgb(255, 214, 40, 90))
    $g.FillPath($degrade, $fond)

    # Loupe avec une double fleche "Go"
    $trait = New-Object System.Drawing.Pen([System.Drawing.Color]::White, 20)
    $trait.StartCap = $trait.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $trait.LineJoin = [System.Drawing.Drawing2D.LineJoin]::Round
    $g.DrawEllipse($trait, 50, 50, 124, 124)
    $g.DrawLine($trait, 160, 160, 204, 204)
    $trait.Width = 16
    foreach ($x in 82, 116) {
        $points = [System.Drawing.Point[]]@(
            (New-Object System.Drawing.Point($x, 88)),
            (New-Object System.Drawing.Point(($x + 24), 112)),
            (New-Object System.Drawing.Point($x, 136)))
        $g.DrawLines($trait, $points)
    }

    $flux = New-Object System.IO.MemoryStream
    $image.Save($flux, [System.Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose()
    $image.Dispose()
    return , $flux.ToArray()
}

$tailles = 16, 24, 32, 48, 64, 128, 256
$images = @{}
foreach ($t in $tailles) { $images[$t] = New-ImagePng $t }

$sortie = New-Object System.IO.MemoryStream
$ecrivain = New-Object System.IO.BinaryWriter($sortie)
$ecrivain.Write([uint16]0)
$ecrivain.Write([uint16]1)
$ecrivain.Write([uint16]$tailles.Count)
$position = 6 + 16 * $tailles.Count
foreach ($t in $tailles) {
    $cote = [byte]($t % 256)
    $ecrivain.Write($cote)
    $ecrivain.Write($cote)
    $ecrivain.Write([byte]0)
    $ecrivain.Write([byte]0)
    $ecrivain.Write([uint16]1)
    $ecrivain.Write([uint16]32)
    $ecrivain.Write([uint32]$images[$t].Length)
    $ecrivain.Write([uint32]$position)
    $position += $images[$t].Length
}
foreach ($t in $tailles) { $ecrivain.Write([byte[]]$images[$t]) }

[System.IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'icone.ico'), $sortie.ToArray())
[System.IO.File]::WriteAllBytes((Join-Path $PSScriptRoot 'icone.png'), $images[256])
"Icone creee."
