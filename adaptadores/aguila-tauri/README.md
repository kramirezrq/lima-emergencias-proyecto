# Águila (Tauri + MapLibre)

Consola del Comandante como app de escritorio. Implementa la fase **H0** de `docs/ux/PLAN-aguila-tauri.md`.

| Pieza | Carpeta | Qué hace |
|---|---|---|
| Núcleo | `../aguila-nucleo` (miembro del workspace) | Escenarios, reproductor, métricas, mapa GeoJSON, validación del mapa, `PuertoComandante`. Sin Tauri. |
| Shell | `.` (fuera del workspace) | Comandos IPC y eventos `aguila://mensaje` / `aguila://reloj`. Cero lógica de negocio. |
| Interfaz | `ui/` (Vite + TypeScript, sin framework) | Reducer `derivar`, paneles, mapa MapLibre GL JS sin red. |

`cargo test --workspace` en la raíz **no** compila este shell (ver `exclude` en `../../Cargo.toml`), así que los equipos no necesitan instalar nada.

## Requisitos en Windows

Comprueba estos requisitos en <https://v2.tauri.app/start/prerequisites/>; no se pudieron verificar en la página oficial al escribir esto.

1. **Microsoft C++ Build Tools** (Visual Studio Installer → carga «Desarrollo para el escritorio con C++»).
2. **WebView2 Runtime**: ya viene en Windows 11 y en Windows 10 actualizado.
3. **Rust con la cadena MSVC**: `rustup default stable-msvc`.
4. **Node.js 22.12 o superior** (lo exige Vitest 5).

## Ejecutar (PowerShell o cmd)

```bash
cd adaptadores\aguila-tauri
```

```bash
npm --prefix ui ci
```

```bash
ui\node_modules\.bin\tauri dev
```

La CLI debe lanzarse desde esta carpeta (donde está `tauri.conf.json`); desde `ui/` falla con «Couldn't recognize the current folder as a Tauri project». Si `rustup` usa la cadena GNU por defecto, ejecuta antes `$env:RUSTUP_TOOLCHAIN="stable-x86_64-pc-windows-msvc"`.

La primera compilación del shell tarda varios minutos. `npm run tauri dev` levanta Vite en `http://127.0.0.1:5173` y abre la ventana.

## Pruebas

```bash
cargo test -p lima-aguila-nucleo
```

```bash
cd adaptadores\aguila-tauri\ui && npm test && npm run typecheck
```

Si cambia un contrato en `contratos/src/evento.rs`, regenera los fixtures que lee Vitest. En PowerShell:

```bash
$env:ACTUALIZAR_FIXTURES=1; cargo test -p lima-aguila-nucleo --test fixtures; Remove-Item Env:ACTUALIZAR_FIXTURES
```

## Instalador

```bash
ui\node_modules\.bin\tauri build
```

Genera instaladores MSI y NSIS en `target\release\bundle\`. El MSI solo se construye en Windows. La CLI de Tauri descarga WiX y NSIS la primera vez.

## Qué hay en el Hito 0

- **Consola**: mapa de Surco (`datos/mapa_surco.json`, © OpenStreetMap contributors) con unidades, incidentes, clínicas y calles cerradas del escenario, más incidentes, plan, unidades, camas y registro de eventos.
- **Escenarios**: los 15; 2 son ejecutables con los falsos y los demás muestran lo que requieren.
- **Métricas**: tiempo de respuesta y la comparación FIFO frente a gravedad (unidades y servicio editables, sobre cualquier escenario).
- **Mapa**: validación (conexo, nodos, aristas) y el tiempo de ruta de cada zona a cada clínica.
- **Doctrina**: la tabla de la v2, con los `supuestos` resaltados.

**Límite:** `Simulador::ejecutar` corre hasta el final, así que Águila **reproduce** el registro ya calculado. Los botones del plan están deshabilitados con el aviso «plan en vivo desde H1». El comando `aprobar_plan` valida contra la doctrina y responde con ese mismo aviso. Para el plan en vivo hace falta una API por pasos en `lima-simulador`.

Los escenarios corren sobre `datos/mapa_ejemplo.json`, como en `simulador/tests`. Sus nodos tienen coordenadas reales cerca de ESAN y se dibujan sobre el fondo de Surco.
