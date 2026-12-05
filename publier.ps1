# Teste le projet puis envoie la mise a jour sur GitHub depuis ce PC.
# Usage : .\publier.ps1 "Description de la mise a jour"
param(
    [Parameter(Mandatory = $true)]
    [string]$Message
)

Set-Location -LiteralPath $PSScriptRoot

function Assert-Success([string]$Etape) {
    if ($LASTEXITCODE -ne 0) {
        Write-Host "Echec : $Etape. Rien de plus n'a ete envoye." -ForegroundColor Red
        exit 1
    }
}

if (-not (Test-Path -LiteralPath ".git")) {
    Write-Host "Aucun depot Git ici. Suivez d'abord la section 'Premiere publication' du README." -ForegroundColor Red
    exit 1
}

cargo test
Assert-Success "les tests"

git add --all
Assert-Success "git add"

git diff --cached --quiet
if ($LASTEXITCODE -ne 0) {
    git commit -m $Message
    Assert-Success "git commit"
} else {
    Write-Host "Aucun nouveau changement a enregistrer."
}

git push -u origin HEAD
Assert-Success "git push"

Write-Host "Mise a jour publiee sur GitHub." -ForegroundColor Green
