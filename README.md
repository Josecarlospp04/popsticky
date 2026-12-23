# PopSticky

Notas adhesivas flotantes que viven en la bandeja del sistema y avisan con una ventana en el centro de la pantalla. Tauri v2, React, TypeScript y Tailwind CSS.

## Desarrollo

Requiere Node 22 o superior y Rust estable.

```bash
npm install
npm run tauri dev
```

| Comando | Qué hace |
| --- | --- |
| `npm run tauri dev` | Abre la app con recarga automática |
| `npm run dev` | Solo la interfaz, con datos de ejemplo, en `http://localhost:1420/?window=main` (también `float-1` y `alert-1`) |
| `npm test` | Pruebas del frontend |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Pruebas de Rust |
| `npm run tauri build` | Instalador para el sistema actual |

Para probar sin tocar tus notas, define `POPSTICKY_DATA_DIR` con otra carpeta (solo en desarrollo).

## Instalador de Windows

`.github/workflows/build-windows.yml` compila en la nube. Se lanza a mano desde **Actions**, al subir cambios a `main` o con una etiqueta `v*`. El instalador se descarga desde los artefactos de la ejecución. No está firmado, así que SmartScreen mostrará un aviso la primera vez.

## Dónde se guardan las notas

En `popsticky.json`, dentro de la carpeta de datos de la app:

- Windows: `%APPDATA%\com.popsticky.desktop`
- macOS: `~/Library/Application Support/com.popsticky.desktop`

Las decisiones de diseño están en [docs/PLAN.md](docs/PLAN.md).
