# E5 · Despachador

Crate: `agentes/despachador` (`agente-despachador`). Puerto: Asignador.

## Qué hace

Convierte incidentes y unidades libres en un plan de asignación y lo propone para su aprobación. Aplica la doctrina, fija el tipo de ambulancia y respeta el tope de unidades y la reserva de una ambulancia.

## Qué escucha

| Evento | Ejemplo mínimo |
|---|---|
| `IncidenteReportado` | `{"ev":"IncidenteReportado","id":"INC-1","tipo":"robo","nodo":1,"distrito":"Surco","gravedad":3,"nivel_emergencia":1}` |
| `UnidadEn` | `{"ev":"UnidadEn","unidad":"U-1","nodo":1,"restante_m":10.0}` |
| `UnidadAveriada` | `{"ev":"UnidadAveriada","unidad":"U-1","causa":"x"}` |
| `CalleCerrada` | `{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}` |
| `CamasDisponibles` | `{"ev":"CamasDisponibles","clinica":"CLI-1","libres":{"UCI":1,"EMERG":1,"GEN":1}}` |
| `PrioridadIncidente` | `{"ev":"PrioridadIncidente","id":"INC-1","prioridad_base":3,"prioridad":0.6,"orden":1}` |
| `PlanAprobado` | `{"ev":"PlanAprobado","plan_id":1}` |
| `PlanRechazado` | `{"ev":"PlanRechazado","plan_id":1,"motivo":"x"}` |
| `PlanInvalidado` | `{"ev":"PlanInvalidado","plan_id":1,"motivo":"x"}` |
| `UnidadSinSenal` (de E10) | `{"ev":"UnidadSinSenal","unidad":"U-1","ultimo_nodo":1,"silencio_s":40.0}` |
| `OrdenSinRespuesta` (de E10) | `{"ev":"OrdenSinRespuesta","unidad":"U-1","incidente":"INC-1","intentos":3}` |
| `ReporteDeCampo` (de E10) | `{"ev":"ReporteDeCampo","unidad":"U-1","categoria":"Averia","nodo":1,"detalle":"falla el motor","confianza":0.86}` |

## Qué publica

| Evento | Ejemplo mínimo |
|---|---|
| `PlanPropuesto` | `{"ev":"PlanPropuesto","plan_id":1,"asignaciones":[],"flujo":0,"demanda_total":0}` |
| `UnidadAsignada` | `{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}` |

Los campos completos de cada evento están en `contratos/src/evento.rs`. El simulador agrega `t` y `origen`.

## Qué lee de la doctrina

- incidentes.*.demanda
- codigos_incendio
- triaje_nts042
- reglas.max_unidades_por_incidente
- reglas.reserva_minima
- reglas.requiere_aprobacion

## Algoritmo

Flujo máximo (Edmonds–Karp propio) sobre un grafo bipartito unidades–incidentes con capacidades igual a la demanda. Oráculo: `petgraph::algo::ford_fulkerson`.

## Entrada y salida de ejemplo

Entrada:

```text
5 incidentes + 8 unidades libres + `doctrina.json` + `PrioridadIncidente` de E6
```

Salida:

```text
{"ev":"PlanPropuesto","plan_id":7,"asignaciones":[{"unidad":"AMB-02","incidente":"INC-017","tipo_ambulancia":"III"}],"flujo":6,"demanda_total":9,"deficit":[{"incidente":"INC-021","tipo":"bomberos","faltan":1}]}
```

El despachador numera los `plan_id` desde 1, de forma consecutiva y sin reutilizarlos.

## Criterios de aceptación

- `flujo` igual al del oráculo en grafos aleatorios.
- Ninguna unidad en dos asignaciones.
- Máximo 12 unidades por incidente y siempre una ambulancia libre.
- Sin `PlanAprobado` no se emite `UnidadAsignada`.
- Un `PlanInvalidado` libera las unidades y dispara un plan nuevo.
- Más incidentes que unidades produce `deficit`, no un error.
- Una unidad con `UnidadSinSenal` (o sin acuse tras `OrdenSinRespuesta`) no cuenta como libre ni segura; se propone otra y, si vuelve la señal, no se duplica la asignación.

Cada criterio se convierte en una prueba; el crate trae una prueba `criterios_de_aceptacion` marcada `#[ignore]` para reemplazar.

## Dependencias y falsos

- Depende de: `contratos`, E6 (prioridad; usa `TriajeFalso`), E8 (aprobación).
- Falsos para probar solo: `TriajeFalso`

## Hitos

| Semana | Entrega |
|---|---|
| 7 | Contrato de asignación |
| 9 | Flujo máximo con demandas |
| 10 | Doctrina en JSON (ya viene en `datos/doctrina.json`: solo la carga) |
| 14 | Plan aprobado desde Águila |

## Fuera de alcance

Calcular rutas (cada unidad lo hace).

## Sustento

El plan requiere aprobación humana: DS 115-2025-PCM, art. 28.11.

## Cómo empezar

1. `cargo test -p agente-despachador`: la prueba de suscripción ya pasa.
2. Implementa `manejar` (y `al_tick` si publicas posiciones) en `agentes/despachador/src/lib.rs`.
3. Escribe las pruebas de los criterios de aceptación y quita el `#[ignore]`.
4. Mantén los archivos por debajo de 200 líneas; si crece, sepáralo por responsabilidad.
5. Un cambio a `lima-contratos` se pide al profesor.
