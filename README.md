# Rust GUI con Docker

Proyecto de ejemplo para programar una aplicacion grafica en Rust sin instalar Rust ni sus dependencias de compilacion en Windows. El codigo permanece en una carpeta local y Docker compila un `.exe` de Windows en `dist`, fuera del contenedor.

La aplicacion muestra «¡Hola, Mundo!» e incluye un editor sencillo con botones para abrir, guardar y guardar como. Los dialogos de seleccion de archivos son nativos de Windows.

## Requisitos

- Windows 10 o posterior.
- Docker Desktop instalado y en ejecucion, con contenedores Linux habilitados.
- PowerShell.

No hace falta instalar Rust, Cargo ni MinGW en Windows. La imagen Docker contiene Rust, el destino Windows GNU y el enlazador cruzado.

## Compilar

Abre PowerShell en la carpeta del proyecto y ejecuta:

```powershell
.\build.ps1
```

La primera ejecucion descarga la imagen base y las dependencias de Rust. El codigo del proyecto se monta temporalmente en el contenedor para compilarse; los artefactos de Cargo permanecen dentro del contenedor. El ejecutable final se copia a:

```text
dist\hola-mundo-rust.exe
```

Los cambios que hagas en `src\main.rs` se incluyen en la siguiente compilacion. Para editar el codigo solo necesitas un editor de texto o IDE en Windows.

## Ejecutar

Cuando termine la compilacion, abre `dist\hola-mundo-rust.exe` desde el Explorador de archivos o desde PowerShell:

```powershell
.\dist\hola-mundo-rust.exe
```

La aplicacion corre directamente en Windows, no dentro de Docker. En el editor puedes abrir archivos de texto o codigo, modificarlos y guardarlos en una ruta local.

## Estructura

- `src\main.rs`: interfaz grafica y manejo de archivos.
- `Cargo.toml`: dependencias de la aplicacion.
- `Dockerfile`: toolchain Rust y compilador cruzado para Windows.
- `.cargo\config.toml`: enlazador y opciones de compilacion para el `.exe`.
- `build.ps1`: crea la imagen, compila y deja el `.exe` en `dist`.

El codigo fuente se queda en el equipo y se comparte con el contenedor solo durante la compilacion. La salida `dist` esta fuera de este, por lo que el ejecutable es facil de localizar y ejecutar. Los binarios generados no se incluyen en Git.

## Limpiar la imagen

Si quieres quitar la imagen local despues de compilar:

```powershell
docker image rm rust-gui-docker:latest
```
