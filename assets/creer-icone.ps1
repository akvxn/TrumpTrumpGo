# Dessine l'icone de TrumpTrumpGo (canard caricature, dessin original) et l'enregistre
# dans assets\icone.ico (plusieurs tailles).
Add-Type -AssemblyName System.Drawing

function New-Couleur([int]$r, [int]$v, [int]$b) { [System.Drawing.Color]::FromArgb(255, $r, $v, $b) }
function New-Pinceau([int]$r, [int]$v, [int]$b) { New-Object System.Drawing.SolidBrush((New-Couleur $r $v $b)) }
function New-Stylo([int]$r, [int]$v, [int]$b, [single]$epaisseur) {
    $stylo = New-Object System.Drawing.Pen((New-Couleur $r $v $b), $epaisseur)
    $stylo.StartCap = $stylo.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    return $stylo
}
# Une forme fermee faite de courbes de Bezier : un point de depart puis des groupes de 3 points.
function New-Forme([int[]]$c) {
    $points = for ($i = 0; $i -lt $c.Count; $i += 2) { New-Object System.Drawing.Point($c[$i], $c[$i + 1]) }
    $forme = New-Object System.Drawing.Drawing2D.GraphicsPath
    $forme.AddBeziers([System.Drawing.Point[]]$points)
    $forme.CloseFigure()
    return $forme
}
function New-Polygone([int[]]$c) {
    $points = for ($i = 0; $i -lt $c.Count; $i += 2) { New-Object System.Drawing.Point($c[$i], $c[$i + 1]) }
    return , [System.Drawing.Point[]]$points
}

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
        (New-Couleur 56 128 246), (New-Couleur 20 36 94))
    $g.FillPath($degrade, $fond)
    $g.SetClip($fond)

    # Costume, chemise et longue cravate rouge
    $g.FillPath((New-Pinceau 22 28 52), (New-Forme @(26,256, 40,200, 76,168, 128,166, 180,168, 216,200, 230,256)))
    $g.FillPolygon((New-Pinceau 255 255 255), (New-Polygone @(92,170, 164,170, 128,232)))
    $g.FillPolygon((New-Pinceau 220 32 48), (New-Polygone @(118,184, 138,184, 133,197, 144,236, 128,256, 112,236, 123,197)))

    # Tete du canard
    $g.FillEllipse((New-Pinceau 255 190 84), 58, 46, 140, 140)

    # Contour clair des yeux, yeux plisses et gros sourcils
    $clair = New-Pinceau 255 222 160
    $g.FillEllipse($clair, 82, 98, 40, 28)
    $g.FillEllipse($clair, 134, 98, 40, 28)
    $oeil = New-Pinceau 35 45 70
    $g.FillEllipse($oeil, 96, 108, 14, 9)
    $g.FillEllipse($oeil, 146, 108, 14, 9)
    $sourcil = New-Stylo 245 214 120 9
    $g.DrawLine($sourcil, 86, 96, 116, 104)
    $g.DrawLine($sourcil, 140, 104, 170, 96)

    # Bec en moue
    $g.FillEllipse((New-Pinceau 222 96 20), 100, 146, 56, 28)
    $g.FillPath((New-Pinceau 247 134 30), (New-Forme @(82,146, 86,126, 108,122, 128,122, 148,122, 170,126, 174,146, 170,164, 148,156, 128,156, 108,156, 86,164, 82,146)))
    $narine = New-Pinceau 150 62 14
    $g.FillEllipse($narine, 114, 132, 6, 5)
    $g.FillEllipse($narine, 136, 132, 6, 5)

    # La grande meche blonde
    $g.FillPath((New-Pinceau 252 208 62), (New-Forme @(60,122, 34,62, 76,18, 138,24, 182,22, 224,44, 220,84, 214,72, 206,70, 198,72, 206,90, 204,108, 196,124, 192,98, 182,86, 168,82, 136,98, 104,62, 76,82, 68,92, 62,106, 60,122)))
    $reflet = New-Stylo 255 236 150 5
    $g.DrawBezier($reflet, 66,78, 78,44, 124,34, 178,46)
    $g.DrawBezier($reflet, 90,66, 120,56, 142,72, 180,62)
    $ombre = New-Stylo 220 164 30 4
    $g.DrawBezier($ombre, 80,76, 112,72, 134,90, 170,76)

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
