# E6 · Triaje

Crate: `agentes/triaje` (`agente-triaje`). Puerto: PriorizadorDeIncidentes.

## Qué hace

Asigna la prioridad de cada incidente y ordena la cola cuando los recursos no alcanzan. Para los médicos traduce el triaje I–IV de la NTS 042 a la escala 1–5 con el mapa de la doctrina.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `CamasDisponibles` | `{"ev":"CamasDisponibles","clinica":"CLI-1","libres":{"UCI":1,"EMERG":1,"GEN":1}}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `PrioridadIncidente` | `{"ev":"PrioridadIncidente","id":"INC-1","prioridad_base":3,"prioridad":0.6,"orden":1}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- incidentes.*.prioridad_base
- triaje_nts042
- tiempo_max_respuesta_s

## Algoritmo

Heurística de aproximación para el problema NP-difícil de elegir qué atender con recursos limitados (tipo mochila o set cover). Se mide la razón de aproximación contra la fuerza bruta.

## Entrada y salida de ejemplo

Entrada:

```text
{"id":"INC-017","tipo":"medico","gravedad":5,"triaje":"I","nodo":412,"t_llegada":8.0}
```

Salida:

```text
{"ev":"PrioridadIncidente","t":30.0,"id":"INC-017","prioridad_base":5,"prioridad":0.92,"orden":1}
```

## Criterios de aceptación

- Triaje I–IV se traduce a 5/4/3/2.
- Razón respecto del óptimo (≤ 10 incidentes) dentro de la cota teórica.
- Tiempo medio de respuesta menor que FIFO en 8 de 10 escenarios con semillas distintas (umbral propuesto).
- Dos incidentes con la misma gravedad se desempatan siempre igual.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, E9 (camas).
- Falsos para probar solo: `ClinicaFalsa`

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Diagnóstico del problema de prioridades |
| 10 | Triaje aproximado y comparación con el óptimo |
| Clase nueva | Agente en `tokio` con canales |
| 14 | Repriorización tras un rechazo |

## Fuera de alcance

Asignar unidades concretas (es de E5).

## Sustento

NTS 042-MINSA/DGSP-V.01: prioridades I a IV. El mapa a la escala 1–5 es propuesta del equipo, no norma.

## Cómo empezar

1. `cargo test -p agente-triaje`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/triaje/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
