# Lima emergencias: contratos para los equipos

> **Estado de la entrega actual:** consultar [estado final y reservas](docs/ESTADO_FINAL.md). El código funcional verificado corresponde a `cf007c2`; este corte sólo corrige documentación. Las instrucciones originales del profesor y los cortes anteriores se conservan como referencias, no como descripción del estado final.

Entrega del profesor (semana 7). Todo compila con `cargo test`.

## Empieza aquí (estudiantes)

Guía visual paso a paso: [`docs/guia-estudiantes.html`](docs/guia-estudiantes.html) (ábrela con doble clic en el navegador). Aquí va el resumen.

### Qué instalar (Windows 10/11)

| Programa | Para qué | Cómo |
|---|---|---|
| **Git** | Bajar y subir el código | <https://git-scm.com/download/win> |
| **Microsoft C++ Build Tools** | Enlazador que Rust necesita en Windows | `winget install Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"` |
| **Rust (cadena MSVC)** | Compilador y `cargo` | <https://rustup.rs>, luego `rustup default stable-msvc` |
| **VS Code** + extensión **rust-analyzer** | Editor | <https://code.visualstudio.com> |
| Cuenta de GitHub | Colaborar en el repositorio privado | El profesor te invita; acepta el correo |

Solo para abrir la consola Águila (opcional): **Node.js 22.12 o superior** y WebView2 (ya viene en Windows 11). Ver `adaptadores/aguila-tauri/README.md`.

Comprueba la instalación en PowerShell:

```powershell
git --version
rustc --version
cargo --version
rustup show active-toolchain   # debe decir ...-msvc
```

### Cómo pedir acceso al repositorio

El repositorio es **privado**: sin invitación, `git clone` falla con «repository not found».

1. Crea tu cuenta en <https://github.com/signup> si no la tienes y activa la verificación en dos pasos.
2. Envía al profesor, por el canal del curso, tu **usuario de GitHub** (el que aparece en `github.com/<usuario>`), tu **código de equipo** (E1 a E10) y tu nombre completo. Un solo mensaje por persona.
3. El profesor te agrega como colaborador (*Settings → Collaborators* del repositorio). Te llega un **correo de GitHub** o una notificación en <https://github.com/codeplai/lima-emergencias/invitations>.
4. **Acepta la invitación** (botón *Accept invitation*). Caduca a los 7 días; si venció, pide otra.
5. Comprueba el acceso abriendo <https://github.com/codeplai/lima-emergencias> con tu sesión iniciada. Si ves el código, ya puedes clonar.
6. La primera vez que hagas `git clone` o `git push`, Git abre una ventana para iniciar sesión en GitHub (Git Credential Manager). Entra con tu cuenta; no uses la contraseña del curso ni la de otra persona.

### Rama de cada equipo

Cada equipo trabaja en **una sola rama**, con este nombre exacto:

| Equipo | Agentes | Rama |
|---|---|---|
| E1 | Ambulancia | `equipo/E1-ambulancia` |
| E2 | Bomberos | `equipo/E2-bomberos` |
| E3 | Policía e Infraestructura | `equipo/E3-policia-infraestructura` |
| E4 | Serenazgo y Cobertura | `equipo/E4-serenazgo-cobertura` |
| E5 | Despachador | `equipo/E5-despachador` |
| E6 | Triaje | `equipo/E6-triaje` |
| E7 | Consenso | `equipo/E7-consenso` |
| E8 | Admisión y Comandante | `equipo/E8-admision-comandante` |
| E9 | Clínicas | `equipo/E9-clinicas` |
| E10 | Enlace de campo | `equipo/E10-enlace-de-campo` |

- **Si la rama ya existe en GitHub** (otra persona de tu equipo la creó): `git fetch` y luego `git switch equipo/E1-ambulancia`.
- **Si todavía no existe** (eres la primera persona): `git switch -c equipo/E1-ambulancia` y `git push -u origin equipo/E1-ambulancia`. Avisa al resto.
- Para no pisarse, cada integrante puede crear una rama hija, por ejemplo `equipo/E1-ambulancia-ana`, y unirla a la del equipo con un Pull Request.
- Nunca hagas `git push` directo a `main`: lo mantiene el profesor.

### Pasos del grupo

1. **Pedir acceso** (sección anterior) y **clonar** (una vez por persona): `git clone https://github.com/codeplai/lima-emergencias.git` y `cd lima-emergencias`.
2. **Verificar el núcleo:** `cargo test --workspace`. Debe terminar en verde (la primera vez compila unos minutos).
3. **Rama del equipo:** la de la tabla anterior (por ejemplo `equipo/E1-ambulancia`). Todo el equipo trabaja desde esa rama o desde ramas hijas.
4. **Leer** `docs/agentes/<tu-documento>.md`, `contratos/src/evento.rs` y `datos/doctrina.json`.
5. **Programar tu agente** en `agentes/<tu-crate>/src/`. Empieza por el hito vigente (`docs/hitos/`).
6. **Probar solo tu agente:** `cargo test -p agente-ambulancia` (el nombre del crate está en su `Cargo.toml`). Convierte los criterios del documento en pruebas y quita el `#[ignore]` de `criterios_de_aceptacion` cuando los cumplas.
7. **Probar con el simulador:** inyecta mensajes en el `Simulador` y usa los falsos de los demás equipos (`falsos/`). Los escenarios dorados están en `escenarios/`.
8. **Antes de subir:** `cargo fmt -p agente-ambulancia`, `cargo clippy -p agente-ambulancia` (con el nombre de tu crate; no formatees todo el repo, para no tocar archivos de otros) y `cargo test --workspace` en verde.
9. **Subir y pedir revisión:** `git add`, `git commit -m "E1: ..."`, `git push -u origin equipo/E1-ambulancia` y abre un Pull Request hacia `main`. Otro integrante lo revisa antes de unirlo.
10. **Actualizar tu rama** con lo nuevo del profesor: `git fetch` y `git merge origin/main`.

Si necesitas un cambio en `contratos`, **no lo edites**: pídelo al profesor (se congelan en la semana 9).

## Qué hay

| Carpeta | Para qué |
|---|---|
| `contratos` | Eventos, tipos de dominio, trait `Agente`, puertos, `Doctrina` y `MapaDeLima`. Sin tokio ni petgraph. |
| `simulador` | Reloj virtual, cola de mensajes y registro. Determinista. |
| `falsos` | Agentes y servicios de mentira (`TriajeFalso` hace de E6, `ClinicaFalsa` de E9, `UnidadFalsa` de las unidades que reportan GPS, `TranscriptorGrabado` e `InterpreteGrabado` de la voz a texto y el LLM de E10). |
| `datos` | `doctrina.json` (v2, con el bloque `enlace` de E10) y su esquema, `radio_grabada.json` (respuestas grabadas del LLM de radio) y los mapas. |
| `escenarios` | Escenarios dorados: entradas y eventos esperados. |
| `adaptadores/canales-tokio` | Ejecutor `tokio` de referencia para el Hito 4 (base mínima): cada agente en su tarea, bandeja acotada, bus y reloj virtual. Ver `docs/hitos/H4-concurrencia.md`. |

## Documentos por agente

Cada agente tiene su documento en `docs/agentes/` y su crate de arranque en `agentes/`. Empieza por `docs/agentes/README.md`.

## Capas

| Carpeta | Capa |
|---|---|
| `contratos` | Dominio: tipos, eventos, doctrina, mapa, trait `Agente`, puertos |
| `agentes/<equipo>` | Casos de uso: un crate por equipo (E1 a E10) |
| `adaptadores` | Infraestructura: `petgraph`, `tokio`, Tauri (Águila), LLM, voz a texto; `axum` solo si H4/H5 piden acceso remoto |

Regla de dependencia: `agentes` y `adaptadores` dependen de `contratos`, nunca al revés ni entre sí.

## Cómo trabaja un equipo

1. Crea su crate en `agentes/<nombre>` y depende de `lima-contratos`.
2. Implementa `Agente`: recibe un `Mensaje`, devuelve `Vec<Evento>`. El simulador pone `t` y `origen`.
3. Prueba solo: inyecta mensajes en el `Simulador` y usa los falsos de los demás.
4. Convierte `MapaDeLima` a `petgraph` en su propio adaptador. `petgraph::algo::astar` y `ford_fulkerson` solo se usan como oráculo en las pruebas.

## Reglas

- Un cambio a `lima-contratos` se pide al profesor; se congelan en la semana 9.
- Los valores de `doctrina.json` listados en `supuestos` no tienen norma pública; los demás sí (ver `respaldo_normativo`).
- Datos siempre simulados.
- Nombres de dominio; nada de `utils` ni `common`. Archivos de menos de 200 líneas.

## Reglas de arquitectura

Salen de la skill `software-architecture` (Clean Architecture y DDD). Valen para todos los equipos.

| Regla | Qué significa aquí |
|---|---|
| Dominio aislado | `contratos` no conoce `tokio`, `petgraph`, `axum` ni el LLM. Eso vive en `adaptadores`. |
| Casos de uso aislados | Cada agente es un crate en `agentes/` que solo depende de `contratos`. Un agente no importa a otro. |
| Lenguaje del dominio | `Despachador`, `Doctrina`, `Incidente`, `UnidadEn`. Nada de `utils`, `helpers`, `common` ni `shared`. |
| Un propósito por módulo | Si un archivo mezcla reglas, entrada y salida, se separa. |
| Librerías primero | Se usa `serde`, `thiserror`, `tracing`, `proptest`, `petgraph`, `tokio`, `axum`. Código propio solo donde se aprende: A*, flujo máximo, Raft y aproximación. |
| Sin reinventar | No se escribe validación, serialización ni reintentos a mano si hay un crate. |
| Retornos tempranos | `let Some(x) = ... else { return ... };` en vez de anidar `if`. |
| Tamaño | Funciones de menos de 50 líneas, archivos de menos de 200, anidación de 3 niveles como máximo. |
| Errores tipados | `thiserror` en los crates; `unwrap` solo en pruebas. |
| Lógica fuera de la interfaz | Águila muestra el estado derivado de los eventos; no decide. |

## Planeación por hitos

El hito 0 es el núcleo: lo entrega el profesor antes de que los equipos escriban código. Los hitos 1 a 5 son de los equipos; el detalle por agente está en `docs/agentes/`.

| Hito | Semana | Responsable | Entrega | Cierra cuando |
|---|---|---|---|---|
| 0 · Núcleo | 7 (antes de los equipos) | Profesor | Contratos, simulador, falsos, doctrina v2 con esquema, mapa y escenarios, documentos por agente | `cargo test --workspace` pasa y cada equipo prueba su agente solo |
| 1 · Base | 7 | Equipos | A*, modelo de camas, contrato de asignación, diagnóstico de prioridades, reporte a incidente, silencio de GPS | La prueba de suscripción pasa y hay una prueba real por agente |
| 2 · Reglas | 9 | Equipos | Destino con camas, demandas por tipo, flujo máximo, reservas, voz a texto, radio con acuse y reintentos | Los contratos se congelan; ya no hay cambios sin acuerdo |
| 3 · Aproximación | 10 | Equipos | Cobertura, triaje aproximado contra el óptimo, derivación, Muse Spark validado, audio de radio con voz a texto y LLM | Comparaciones con fuerza bruta y oráculos en verde |
| 4 · Concurrencia | Clase nueva | Equipos | Cada agente sobre `tokio` con canales, Águila con mapa | Los escenarios dorados dan lo mismo que en el simulador |
| 5 · Tolerancia | 14 | Equipos | Raft completo, reasignación, recuperación si cae la central, plan aprobado desde Águila | Escenarios de falla en verde |

Presentación pública del proyecto: semana 15 o 16. Cada hito tiene su archivo en `docs/hitos/`.

### Hito 0, estado del núcleo

- [x] `contratos`: eventos, tipos, `Agente`, puertos, `Doctrina`, `MapaDeLima`
- [x] `simulador` determinista y `falsos` (`TriajeFalso`, `ClinicaFalsa`, `UnidadFalsa`, `TranscriptorGrabado`, `InterpreteGrabado`)
- [x] `datos/doctrina.json` v2 con esquema; nombres de eventos fijados
- [x] Mapa de ejemplo y un escenario dorado (`incendio_con_heridos`)
- [x] Un documento y un crate de arranque por agente
- [x] Mapa real de Santiago de Surco y distritos vecinos (`datos/mapa_surco.json`, generado con `datos/generar_mapa`)
- [x] Los 15 escenarios dorados en `escenarios/` (2 corren con los falsos; 13 esperan a los agentes reales, ver `requiere`)
- [x] Métricas: tiempo medio de respuesta y comparación con una cola FIFO (`simulador/src/metricas.rs`, `comparacion.rs`)
- [x] Conversión de referencia `MapaDeLima` a `petgraph` (`adaptadores/grafo`)
- [x] Águila de escritorio (Tauri + MapLibre) con el Hito 0 dentro: núcleo en `adaptadores/aguila-nucleo`, shell en `adaptadores/aguila-tauri` (ver su README y `docs/ux/PLAN-aguila-tauri.md`)
- [x] Ejecutor `tokio` de referencia del Hito 4 (`adaptadores/canales-tokio`), base mínima: los 2 escenarios con falsos dan los mismos eventos que el simulador
- [ ] Congelar contratos (semana 9)
