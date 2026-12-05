# Cree l'executable Windows dans dist\Trumptrumpgo.exe
Set-Location -LiteralPath $PSScriptRoot

cargo build --release
if ($LASTEXITCODE -ne 0) {
    Write-Host "Echec de la compilation." -ForegroundColor Red
    exit 1
}

New-Item -ItemType Directory -Force dist | Out-Null
try {
    Copy-Item -LiteralPath "target\release\trumptrumpgo.exe" -Destination "dist\Trumptrumpgo.exe" -Force -ErrorAction Stop
} catch {
    Write-Host "Copie impossible : fermez Trumptrumpgo puis recommencez." -ForegroundColor Red
    exit 1
}

Write-Host "Executable cree : $PSScriptRoot\dist\Trumptrumpgo.exe" -ForegroundColor Green
