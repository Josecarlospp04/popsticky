# PopSticky

Notas adhesivas flotantes que viven en la bandeja del sistema y avisan con una ventana en el centro de la pantalla. Tauri v2, React, TypeScript y Tailwind CSS.

## Cómo probar la app

Requiere Node ^22.22.2, ^24.15.0 o >=26.0.0 y Rust estable. Para desarrollar con Tauri v2, además:

- **macOS:** Ventura (13) o posterior y Xcode Command Line Tools (para escritorio basta con ejecutar `xcode-select --install`; Xcode completo también sirve).
- **Windows:** Microsoft C++ Build Tools con la opción **Desktop development with C++**, Microsoft Edge WebView2 Runtime y Rust con el toolchain MSVC predeterminado (`rustup default stable-msvc`). WebView2 ya está incluido en Windows 10 versión 1803 o posterior.

Fuente: [requisitos oficiales de Tauri v2](https://v2.tauri.app/start/prerequisites/).

```bash
git clone https://github.com/Josecarlospp04/popsticky.git
cd popsticky
npm install
npm run tauri dev
```

`npm run tauri dev` abre la app con recarga automática. Para ver solo la interfaz, con datos de ejemplo, ejecuta `npm run dev` y abre `http://localhost:1420/?window=main` (también `float-1` y `alert-1`).

Pruebas:

```bash
npm test                                          # frontend
cargo test --manifest-path src-tauri/Cargo.toml   # Rust
```

## Desarrollo

| Comando | Qué hace |
| --- | --- |
| `npm run tauri build` | Instalador para el sistema actual |

Para probar sin tocar tus notas, define `POPSTICKY_DATA_DIR` con otra carpeta (solo en desarrollo).

## Instalador de Windows

`.github/workflows/build-windows.yml` compila en la nube. Se lanza a mano desde **Actions**, al subir cambios a `main` o con una etiqueta `v*`. El instalador se descarga desde los artefactos de la ejecución. No está firmado, así que SmartScreen mostrará un aviso la primera vez.

## Dónde se guardan las notas

En `popsticky.json`, dentro de la carpeta de datos de la app:

- Windows: `%APPDATA%\com.popsticky.desktop`
- macOS: `~/Library/Application Support/com.popsticky.desktop`

Las decisiones de diseño están en [docs/PLAN.md](docs/PLAN.md).
