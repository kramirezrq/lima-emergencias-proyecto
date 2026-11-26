# Plan: Águila como app Rust (Tauri + MapLibre) con el Hito 0 dentro

Estado: **fase H0 implementada** (noviembre de 2026). El resto de fases sigue como propuesta. Lo marcado **(sin verificar)** debe confirmarse antes de comprometerse.

## Estado de la implementación (H0)

| Pieza | Dónde | Verificado |
|---|---|---|
| Núcleo sin Tauri | `adaptadores/aguila-nucleo` | `cargo test -p lima-aguila-nucleo`: 22 pruebas, incluidos 84,3 s frente a 141,4 s |
| Shell Tauri | `adaptadores/aguila-tauri` (excluido del workspace) | Compila y corre en Linux (WebKitGTK), en desarrollo (`devUrl`) y con el frontend empaquetado (`custom-protocol`) |
| Interfaz | `adaptadores/aguila-tauri/ui` | Vitest: reducer, contrato de los 23 eventos contra fixtures de Rust y estado dorado de los 2 escenarios ejecutables |
| Mapa | MapLibre GL JS 6.16 | Calles de Surco, unidades, clínicas, incidentes con pulso, cierres y asignaciones; modo claro y oscuro |

Decisiones tomadas: las de la §9 tal como se recomiendan. Además:

- **Versiones fijadas:** `tauri` 2.12, `tauri-build` 2.7, `maplibre-gl` 6.16.0, `@tauri-apps/api` y `@tauri-apps/cli` 2.12.4, `vite` 8, `typescript` 7, `vitest` 5 (exige Node 22.12 o superior).
- **Worker de MapLibre 6:** se registra con `setWorkerUrl` y un import `?url` de Vite. MapLibre arma esa URL con `import.meta.url`, que no es http(s) con el protocolo `tauri://`.
- **CSP:** `worker-src 'self' blob:`, `child-src 'self' blob:`, `img-src 'self' data: blob:`, `style-src 'self' 'unsafe-inline'`, `connect-src ipc: http://ipc.localhost`. Probada en Linux; en Windows **(sin verificar)**.
- **Orden de eventos:** el shell emite `aguila://mensaje` y `aguila://reloj` con el candado tomado, para que un «Reiniciar» nunca quede detrás de un avance del reloj.
- **Mapa de los escenarios:** los escenarios corren sobre `datos/mapa_ejemplo.json`, como en `simulador/tests`. Sus nodos (coordenadas reales cerca de ESAN) se dibujan sobre el fondo de `mapa_surco.json`.
- **Comandos extra:** `reiniciar` y `sesion_actual` (para redibujar tras recargar la interfaz). `comparar_orden` recibe además el escenario, que puede ser cualquiera de los 13.
- **Datos incluidos en el binario:** doctrina, mapas y escenarios, así el instalador de Windows no depende de rutas. Una prueba exige que la lista coincida con `escenarios/`.

Sin verificar en Windows: la compilación con MSVC y WebView2, `npm run tauri dev` y `tauri build` (MSI/NSIS). Las páginas oficiales de Tauri y MapLibre no fueron accesibles desde el entorno de desarrollo.

## 1. Contexto y objetivo

`docs/ux/aguila-ux.html` es una maqueta de un solo archivo (JS vanilla, mapa SVG, estado derivado con `derivar()`). El objetivo es convertirla en la app real de Águila:

- **Shell de escritorio** con Tauri 2 y **mapa** con MapLibre GL JS.
- **Backend local en Rust** que ejecuta el núcleo del Hito 0: `lima-contratos`, `lima-simulador`, `lima-falsos`, `lima-adaptadores-grafo`, `datos/doctrina.json`, `datos/mapa_surco.json`, métricas y los 13 escenarios de `escenarios/`.
- La interfaz **no decide**: muestra el estado derivado de los eventos y solo publica `PlanAprobado`, `PlanRechazado` y `PlanInvalidado` (E8, `docs/agentes/E8-comandante.md`).

## 2. Arquitectura

Regla de dependencia del README: `agentes` y `adaptadores` dependen de `contratos`, nunca al revés ni entre sí.

| Pieza | Dónde vive | Depende de | Responsabilidad |
|---|---|---|---|
| Tipos y eventos | `contratos` (sin cambios) | serde, thiserror | `Evento`, `Mensaje`, `MapaDeLima`, `Doctrina` |
| Núcleo de la app | `adaptadores/aguila-nucleo` (**miembro del workspace**) | contratos, simulador, falsos, adaptadores/grafo | Casos de uso sin Tauri: cargar escenario, correr, comparar órdenes, validar mapa, `PuertoComandante` |
| Shell Tauri | `adaptadores/aguila-tauri` (**excluido del workspace**, ver §7) | aguila-nucleo, tauri | Comandos IPC y emisión de eventos; cero lógica de negocio |
| Interfaz | `adaptadores/aguila-tauri/ui` (Vite + TS) | maplibre-gl, `@tauri-apps/api` | Reducer `derivar`, paneles, mapa |
| Ejecutor tokio (H4) | `adaptadores/canales-tokio` (ya previsto en H4) | contratos | Sustituye al ejecutor síncrono sin tocar la UI |

**Puerto del Comandante.** Un trait `PuertoComandante { aprobar(PlanId); rechazar(PlanId, motivo); invalidar(PlanId, motivo) }` definido en `aguila-nucleo` (no en `contratos`). Cada llamada valida contra `reglas.requiere_aprobacion` y `reglas.permitir_invalidar_plan_aprobado` de la doctrina e inyecta el evento correspondiente con origen `comandante`.

**Tauri frente a axum + WebSocket.** El README (l.25) y E8/H4 nombran `axum` + WebSocket para Águila.

| | Tauri (comandos + eventos) | axum + WebSocket |
|---|---|---|
| Pros | App de escritorio única, sin puertos ni CORS, empaquetado en instalador, mismo proceso que el simulador | Funciona en navegador y en remoto; un servidor para varios clientes |
| Contras | Requiere WebView2/toolchain en cada PC; no sirve para varios Comandantes | Hay que levantar y asegurar un servidor; más piezas para el curso |

**Recomendación:** Tauri como shell principal de H0 a H3. `aguila-nucleo` queda agnóstico del transporte; si H4/H5 necesitan acceso remoto, se agrega `adaptadores/aguila-axum` como segundo adaptador sobre el mismo núcleo. Esto exige **actualizar** `README.md` (l.25), `docs/agentes/E8-comandante.md` y `docs/hitos/H4-concurrencia.md`, que hoy dicen axum.

**Qué toca `lima-contratos` y qué no**

| Cambio | ¿Toca `lima-contratos`? | Nota |
|---|---|---|
| Eventos, `Mensaje`, aprobar/rechazar/invalidar | No | Ya existen en `contratos/src/evento.rs` |
| Puerto del Comandante, DTOs de IPC | No | Viven en `aguila-nucleo` |
| `derive(TS)` / `specta::Type` sobre los tipos | **Sí** (atributos, idealmente tras un feature opcional) | Lo pide el profesor; congelamiento en la semana 9 |
| `DestinoInalcanzable` | **Sí** | Ya pendiente para el Hito 2 |
| API por pasos del simulador (`avanzar_hasta`), dueño de mapa y doctrina | No, es `lima-simulador` | Ver §5 y decisión 3 |

## 3. Mapa con MapLibre GL JS

- **Datos:** `obtener_mapa` convierte `datos/mapa_surco.json` a GeoJSON en Rust (LineString por arista, Point por nodo/zona/clínica). Usa lat/lon reales; la maqueta usaba coordenadas proyectadas a mano.
- **Estilo sin red:** estilo v8 propio con una capa `background` y solo fuentes GeoJSON. Sin tiles externos ni claves.
- **Texto en el mapa:** una capa `symbol` con `text-field` necesita `glyphs` (PBF de fuentes). Offline hay que empaquetar glifos o dibujar las etiquetas como marcadores HTML. **(sin verificar la mejor opción)**

| Capa | Tipo | Fuente | Se actualiza |
|---|---|---|---|
| Calles menores y mayores | line | `calles` (estática, ~6 619 aristas) | Una vez |
| Distritos y zonas | symbol / circle | `zonas` | Una vez |
| Clínicas | symbol | `clinicas` + camas | Con `CamasDisponibles` |
| Calles cerradas | line | `cierres` | Con `CalleCerrada` y `CalleReabierta` |
| Rutas | line | `rutas` | Con `UnidadAsignada` |
| Unidades | symbol | `unidades` | Cada 5 s (`UnidadEn`) |
| Incidentes | circle (pulso por `paint` animado) | `incidentes` | Con `IncidenteReportado` |

- **Tiempo real:** `setData` solo en las fuentes pequeñas (unidades, rutas, cierres, incidentes). Las calles no se vuelven a enviar. Entre eventos de 5 s, el cliente interpola la posición de cada unidad con `requestAnimationFrame`, como hace la maqueta.
- **Rendimiento:** 4 819 nodos y 6 619 aristas son pocos para MapLibre (WebGL); el JSON pesa ~1,1 MB. Medirlo en la primera fase en vez de suponerlo.
- **Licencias y CSP:** MapLibre GL JS es BSD-3-Clause y Tauri MIT/Apache-2.0 **(sin verificar en las páginas oficiales)**. Los datos de `mapa_surco.json` vienen de OpenStreetMap (ODbL): la UI debe mostrar «© OpenStreetMap contributors». En `tauri.conf.json` hay que fijar una CSP que permita los workers de MapLibre (`worker-src blob:`, `img-src data: blob:`, según su guía de CSP) **(sin verificar)**.
- **Versiones:** `maplibre-gl` 5.x y `tauri` 2.12.x aparecen en búsquedas, pero no pude confirmar la última en npm ni en crates.io. Fijar con `npm view maplibre-gl version` y `cargo search tauri` el día de empezar.

## 4. Contrato IPC y frontend

**Comandos Tauri** (`#[tauri::command]`, delgados, delegan en `aguila-nucleo`):

| Comando | Entrada | Salida | Usa |
|---|---|---|---|
| `listar_escenarios` | — | nombre, `requiere`, ejecutable (sí/no) | `simulador::Escenario` |
| `cargar_escenario` | nombre | resumen y duración | `Escenario`, `Simulador::nuevo/inyectar` |
| `iniciar`, `pausar`, `avanzar(dt)` | — | — | ejecutor (§5) |
| `fijar_velocidad` | ×1, ×10, ×30 | — | reloj de reproducción |
| `aprobar_plan` | `plan_id` | — | `PuertoComandante` |
| `rechazar_plan`, `invalidar_plan` | `plan_id`, `motivo` (obligatorio) | — | `PuertoComandante` |
| `obtener_mapa` | — | GeoJSON | `MapaDeLima` |
| `obtener_doctrina` | — | doctrina v2 y claves `supuesto` | `Doctrina` |
| `validar_mapa` | — | conexo, nodos, aristas, rutas zona → clínica | `MapaDeLima::validar`, `GrafoDeLima::ruta` |
| `metricas` | — | tiempos de respuesta y media | `simulador::tiempos_de_respuesta` |
| `comparar_orden` | unidades, `servicio_s` | espera media y ponderada, FIFO vs gravedad | `atender`, `resumir`, `PriorizadorFifo`, `PriorizadorPorGravedad` |

**Eventos hacia la UI.** Un solo canal, `aguila://mensaje`, con cada `Mensaje` serializado por serde tal cual (`{t, origen, ev, …}`). Más `aguila://reloj` con el tiempo de simulación. Para ráfagas, Tauri 2 ofrece canales (`ipc::Channel`) **(sin verificar la API exacta)**.

**Tipos compartidos.**

| Opción | A favor | En contra |
|---|---|---|
| `ts-rs` / `specta` + `tauri-specta` | Tipos TS generados, sin deriva | Exige `derive` en `contratos`; `tauri-specta` v2 sigue en candidatas (`rc`) y recomienda fijar versión exacta **(sin verificar `ts-rs`)** |
| **TS escritos a mano + fixtures JSON (recomendado ahora)** | Sin tocar `contratos` | Hay que mantener ~21 variantes |

Con los fixtures, un test en Rust serializa una muestra de cada `Evento` y un test TS la lee: si un contrato cambia, falla. Cuando el profesor autorice el `derive`, se migra.

**Frontend: TypeScript + Vite, sin framework.** La maqueta ya es vanilla y su reducer `derivar()` se porta casi literal a `estado/derivar.ts` (función pura de `Mensaje[]` a estado). El panel de estado cabe en componentes pequeños con `innerHTML`. Si el estado crece (H4/H5), migrar los paneles a Svelte o Solid no toca el reducer ni el mapa.

## 5. El Hito 0 dentro de Águila

| Pantalla | Qué muestra | Reusa |
|---|---|---|
| Escenarios | Los 13, con insignia «ejecutable» (2 hoy) o «requiere: despachador, comandante…» | `Escenario.requiere` |
| Reproductor | Registro del simulador con reloj, velocidad y el estado derivado | `Simulador::ejecutar`, `TriajeFalso`, `ClinicaFalsa` |
| Métricas | Tiempo de respuesta por incidente y media; FIFO frente a por gravedad con unidades y servicio editables | `tiempos_de_respuesta`, `atender`, `resumir`, priorizadores |
| Mapa | Conexo, nodos y aristas, rutas entre zonas y clínicas con su tiempo | `MapaDeLima::validar`, `GrafoDeLima` |
| Doctrina | Tabla de la doctrina v2; los valores `supuesto: true` resaltados | `Doctrina` |

**Límite real del Hito 0.** Hoy `Simulador::ejecutar(self)` corre hasta el final y devuelve el registro: sirve para **reproducir**, no para aprobar un plan a mitad de la corrida. Además guarda `&MapaDeLima` y `&Doctrina`, lo que complica un estado compartido en Tauri. En H0 la app reproduce el registro ya calculado y los botones del plan se muestran deshabilitados con el aviso «plan en vivo desde H1». Para el plan en vivo hace falta, en `lima-simulador`, una API por pasos (`avanzar_hasta(t)`) con `Arc` para mapa y doctrina; es del núcleo, no de `contratos`.

## 6. Fases alineadas con los hitos

| Fase | Entregable | Criterio de hecho | Riesgo |
|---|---|---|---|
| **H0** (semana 7) | Shell Tauri, mapa MapLibre, reproductor de los escenarios ejecutables, métricas, doctrina, validación del mapa | `cargo test -p lima-aguila-nucleo` en verde; `cargo tauri dev` abre la app; el estado de la UI para `incendio_con_heridos` coincide con el registro (fixture) | Toolchain de Tauri en los PCs; CSP y glifos de MapLibre |
| **H1 / H2** (7 y 9) | Planes reales: aprobar, rechazar e invalidar sobre el despachador de E5; registro de agentes por nombre para los `requiere` | Un escenario con `requiere: [despachador, comandante]` corre y se ve igual que en el simulador | Depende de que E5 entregue; API por pasos del simulador |
| **H3** (10) | Panel de métricas con el triaje real de E6, varias semillas y FIFO | «8 de 10 escenarios» reproducible desde la UI | Definir la métrica (media simple vs ponderada) |
| **H4** (clase nueva) | Ejecutor `tokio` (`canales-tokio`); eventos en tiempo real; opcional `aguila-axum` | Mismos resultados que el simulador en los escenarios dorados; sin pérdida de mensajes en corrida larga | El orden de mensajes cambia: las pruebas no deben depender de él |
| **H5** (14) | Panel de réplicas y líder (E7), fallas de los escenarios 11 y 12, aprobación integrada | Un plan solo se ejecuta tras el Sí; uno invalidado se detiene | Los eventos de Raft son internos de E7 y no están en `contratos` |

## 7. Estructura, workspace y entorno

```text
adaptadores/
├─ grafo/                 (existente)
├─ aguila-nucleo/         (lib, miembro del workspace)
│  └─ src/{escenarios.rs, reproductor.rs, metricas.rs, comando.rs, mapa_geojson.rs}
└─ aguila-tauri/          (excluido del workspace)
   ├─ Cargo.toml          ([workspace] propio vacío)
   ├─ tauri.conf.json
   ├─ src/{main.rs, comandos.rs}
   └─ ui/
      ├─ index.html, vite.config.ts, package.json
      └─ src/{main.ts, ipc/, estado/derivar.ts, mapa/capas.ts, paneles/}
```

- **`Cargo.toml` raíz:** `members` ya incluye `adaptadores/*`; agregar `exclude = ["adaptadores/aguila-tauri"]`. Motivo: `cargo test --workspace` es el criterio de cierre del Hito 0 y compilar Tauri exige WebView2 en Windows y dependencias del sistema en Linux. Así los equipos siguen sin instalar nada. El shell va con su propio `Cargo.lock` y dependencias por `path`.
- **Dependencias del shell:** `tauri` 2.x, `tauri-build`, `serde`, `serde_json`; opcional `tauri-specta` (rc) y `specta`. UI: `vite`, `typescript`, `maplibre-gl`, `@tauri-apps/api`, `@tauri-apps/cli`, `vitest`.
- **Windows:** Rust (MSVC) con Build Tools de Visual Studio (carga de C++), Node.js, WebView2 Runtime (viene en Windows 11), y `npm run tauri dev`. **(sin verificar los requisitos exactos de la versión actual)**
- **Empaquetado:** `tauri build` genera instalador para Windows (MSI y/o NSIS) **(sin verificar)**.

## 8. Pruebas

| Nivel | Qué | Herramienta |
|---|---|---|
| Unitarias del reducer | `derivar` con cada evento y con ráfagas | Vitest |
| Contrato de tipos | Fixtures de cada `Evento` serializados en Rust y leídos en TS | `cargo test` + Vitest |
| Integración dorada | La UI, alimentada con el registro de cada escenario ejecutable, muestra los mismos planes, déficits, respuestas y camas que el registro | Fixtures `*.jsonl` generados por `aguila-nucleo` |
| Núcleo de la app | Comandos sobre escenarios, `comparar_orden` con los valores a mano del Hito 0 (84,3 s frente a 141,4 s) | `cargo test -p lima-aguila-nucleo` |
| e2e opcional | Frontend con IPC simulado en Playwright (`mockIPC` de `@tauri-apps/api`), o `tauri-driver` con WebDriver **(sin verificar ambos)** | Playwright / WebDriver |
| Accesibilidad | Contrastes AA ya medidos en la maqueta, foco visible, `aria-live`, `prefers-reduced-motion` | revisión + axe |

## 9. Decisiones abiertas

| # | Decisión | Recomendación |
|---|---|---|
| 1 | Tauri o axum + WebSocket | Tauri de H0 a H3; `aguila-axum` solo si H4/H5 piden acceso remoto; actualizar README, E8 y H4 |
| 2 | Tipos TS: a mano o `derive` en `contratos` | A mano con fixtures ahora; `derive` opcional tras la semana 9 |
| 3 | API por pasos del simulador | Agregarla en `lima-simulador` antes del H1 (dueño de mapa y doctrina con `Arc`) |
| 4 | Compilar Tauri dentro de `cargo test --workspace` | No: excluirlo del workspace para no exigir instalar nada a los equipos |
| 5 | Etiquetas offline en MapLibre | Marcadores HTML en H0; glifos empaquetados solo si hacen falta |
| 6 | Quién construye Águila | El profesor entrega shell, reducer y panel del Hito 0; E8 extiende los paneles en H4 y H5 (`agentes/comandante` queda para la lógica del puerto) |

## Lo que no pude verificar

Última versión de `tauri` (2.12.2 aparece en búsquedas) y de `maplibre-gl` (5.x); estado de `ts-rs`; la API de `Channel`, `mockIPC` y `tauri-driver`; la CSP exacta y las licencias en sus páginas oficiales; requisitos y formatos de empaquetado en Windows; la mejor opción de etiquetas offline.
