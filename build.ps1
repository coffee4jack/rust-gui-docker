$ErrorActionPreference = "Stop"

$projectRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$outputDirectory = Join-Path $projectRoot "dist"

New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null

docker build -t rust-gui-docker:latest $projectRoot
if ($LASTEXITCODE -ne 0) {
    throw "No se pudo crear la imagen Docker."
}

docker run --rm `
    --volume "${projectRoot}:/workspace" `
    --volume "${outputDirectory}:/out" `
    rust-gui-docker:latest
if ($LASTEXITCODE -ne 0) {
    throw "No se pudo compilar el ejecutable."
}

Write-Host "Ejecutable creado en: $(Join-Path $outputDirectory 'hola-mundo-rust.exe')"
