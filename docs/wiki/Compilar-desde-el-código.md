# Compilar desde el código

> In English: [Build from source](Build-from-source)

## Qué hace falta

- Windows 10 u 11, de 64 bits.
- [Rust](https://rustup.rs/). La versión exacta está en `rust-toolchain.toml` y `rustup` la instala sola.
- Visual Studio Build Tools con «Desarrollo para el escritorio con C++» (el enlazador de MSVC, el compilador de
  recursos y un SDK de Windows).
- Para abrir la ventana de configuración: el runtime WebView2. Node.js solo hace falta para `scripts/check-repo.mjs`.
- [PowerShell 7](https://learn.microsoft.com/powershell/scripting/install/installing-powershell-on-windows) (`pwsh`)
  para los scripts de `scripts\`. Windows trae el antiguo Windows PowerShell, que es otro programa.

No hay paquetes de npm: la ventana de configuración es HTML, CSS y JavaScript sin más, incrustados al compilar.

## Comandos

```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
node scripts\check-repo.mjs
cargo build --release --locked
pwsh scripts\package.ps1     # dist\Enye con los dos programas
pwsh scripts\install.ps1     # los copia a %LOCALAPPDATA%\Programs\Enye, añade Enye al menú Inicio y lo arranca
pwsh scripts\install.ps1 -Uninstall
```

## Organización

| Ruta | Qué es |
| --- | --- |
| `crates/core` | Lógica sin llamadas a Windows: la máquina de estados del gesto, las tablas de caracteres, la configuración y la detección de juegos. Aquí están todas las pruebas unitarias |
| `crates/agent` | `enye.exe`: gancho de teclado, barra e icono de la bandeja. Un solo hilo, Win32 declarado a mano |
| `crates/settings` | `enye-settings.exe`: la ventana Tauri; `ui/` tiene la interfaz y `ui/i18n.js` sus textos |
| `scripts` | Empaquetado, instalación local y reglas del repositorio |
| `.github/workflows` | `ci.yml` (cada cambio) y `release.yml` (tags) |

## Probar el programa de verdad

La máquina de estados se prueba con un teclado simulado (`cargo test`). Otras cinco herramientas ejercitan los
programas reales:

- `enye.exe --selftest space` (o `arrows`) abre un cuadro de texto pequeño, teclea en él a través del gancho real y
  comprueba el resultado. Toma el foco del teclado unos segundos y se niega a correr si hay otro Enye activo.
- `enye.exe --probe` hace el gesto desde un segundo proceso contra el Enye que ya está en ejecución.
- `node scripts/ui-check.mjs target\release\enye-settings.exe <carpeta>` abre la ventana de configuración sobre una
  carpeta de configuración desechable, recorre todas las páginas por el puerto de depuración de WebView2 y deja
  capturas en `<carpeta>` (claro, oscuro, tema de contraste y ventana estrecha). `scripts/shots.mjs` rehace las
  capturas del README.
- `scripts\gesture-test.ps1` hace el gesto contra el Enye en ejecución en programas reales que abre él mismo (una
  página del navegador y su barra de direcciones, consolas, el cuadro Ejecutar, el Explorador, la búsqueda de Inicio,
  el Bloc de notas), lee lo que quedó escrito y dice dónde se abrió la barra. Su cabecera enumera los casos.
- `scripts\install-check.ps1` prueba el instalador de principio a fin en carpetas desechables: una primera
  instalación, una actualización, un fallo a medias y la desinstalación. Cierra cualquier Enye en marcha, así que está
  pensado para la máquina de las comprobaciones automáticas; fuera de ahí pide `-Here`.

## Publicar una versión

1. Pon la versión en `Cargo.toml`, `crates/settings/tauri.conf.json`, `crates/agent/enye.rc` y
   `crates/agent/enye.manifest`, y añade la entrada a `CHANGELOG.md`. `node scripts\check-repo.mjs` comprueba que
   coinciden.
2. Mezcla en `main` con un pull request y las comprobaciones en verde.
3. Sube un tag `vX.Y.Z` sobre ese commit. El flujo de publicación hace el resto; mira
   [docs/signing.es.md](https://github.com/ZahiriNatZuke/enye/blob/main/docs/signing.es.md).
