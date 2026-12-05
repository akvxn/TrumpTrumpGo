# Cree l'executable Windows dans dist\TrumpTrumpGo.exe
Set-Location -LiteralPath $PSScriptRoot

cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "Echec de la compilation." -ForegroundColor Red
    exit 1
}

New-Item -ItemType Directory -Force dist | Out-Null
try {
    # Supprimer d'abord : sinon Windows conserve l'ancienne casse du nom.
    if (Test-Path -LiteralPath "dist\TrumpTrumpGo.exe") {
        Remove-Item -LiteralPath "dist\TrumpTrumpGo.exe" -Force -ErrorAction Stop
    }
    Copy-Item -LiteralPath "target\release\trumptrumpgo.exe" -Destination "dist\TrumpTrumpGo.exe" -ErrorAction Stop
} catch {
    Write-Host "Copie impossible : fermez TrumpTrumpGo puis recommencez." -ForegroundColor Red
    exit 1
}

Write-Host "Executable cree : $PSScriptRoot\dist\TrumpTrumpGo.exe" -ForegroundColor Green
